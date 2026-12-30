//! Assignments, definitions and the other commands of every mode.
//!
//! Methods of [`Tex`]:
//!
//! - [`get_r_token`](crate::Tex::get_r_token): When a control sequence is to be defined, by `\def` or `\let` or something similar, the `get_r_token` routine will substitute a special control sequence for a token that is not redefinable.
//! - [`do_register_command`](crate::Tex::do_register_command): We use the fact that `register<advance<multiply<divide`.
//! - [`alter_aux`](crate::Tex::alter_aux)
//! - [`alter_prev_graf`](crate::Tex::alter_prev_graf)
//! - [`alter_page_so_far`](crate::Tex::alter_page_so_far)
//! - [`alter_integer`](crate::Tex::alter_integer)
//! - [`alter_box_dimen`](crate::Tex::alter_box_dimen)
//! - [`new_font`](crate::Tex::new_font)
//! - [`new_interaction`](crate::Tex::new_interaction)
//! - [`prefixed_command`](crate::Tex::prefixed_command): If the user says, e.g., ‘`\global\global`’, the redundancy is silently accepted.
//! - [`do_assignments`](crate::Tex::do_assignments): Here is a procedure that might be called ‘Get the next non-blank non-relax non-call non-assignment token’.
//! - [`open_or_close_in`](crate::Tex::open_or_close_in)
//! - [`issue_message`](crate::Tex::issue_message)
//! - [`shift_case`](crate::Tex::shift_case)
//! - [`show_whatever`](crate::Tex::show_whatever)
//! - [`give_err_help`](crate::Tex::give_err_help): The `error` routine calls on `give_err_help` if help is requested from the `err_help` parameter.
//!
//! # Mode-independent processing
//!
//! Part 49 of the book, §1393 to §1483.
//!
//! ## §1393
//!
//! The long [`main_control`] procedure has now been fully specified, except for
//! certain activities that are independent of the current mode. These activities
//! do not change the current vlist or hlist or mlist; if they change anything,
//! it is the value of a parameter or the meaning of a control sequence.
//!
//! Assignments to values in [`eqtb`] can be global or local. Furthermore, a
//! control sequence can be defined to be ‘`\long`’, ‘`\protected`’,
//! or ‘`\outer`’, and it might or might not be expanded. The prefixes
//! ‘`\global`’, ‘`\long`’, ‘`\protected`’,
//! and ‘`\outer`’ can occur in any order. Therefore we assign binary numeric
//! codes, making it possible to accumulate the union of all specified prefixes
//! by adding the corresponding codes.  (Pascal’s `set` operations could also
//! have been used.)
//!
//! ## §1395
//!
//! Every prefix, and every command code that might or might not be prefixed,
//! calls the action procedure [`prefixed_command`]. This routine accumulates
//! a sequence of prefixes until coming to a non-prefix, then it carries out
//! the command.
//!
//! ## §1399
//!
//! The previous routine does not have to adjust `a` so that `a mod 4=0`,
//! since the following routines test for the `\global` prefix as follows.
//!
//! ## §1402
//!
//! Here’s an example of the way many of the following routines operate.
//! (Unfortunately, they aren’t all as simple as this.)
//!
//! ## §1403
//!
//! When a [`def`] command has been scanned,
//! [`cur_chr`] is odd if the definition is supposed to be global, and
//! `cur_chr>=2` if the definition is supposed to be expanded.
//!
//! ## §1404
//!
//! Both `\let` and `\futurelet` share the command code [`let`].
//!
//! ## §1407
//!
//! A `\chardef` creates a control sequence whose `cmd` is [`char_given`];
//! a `\mathchardef` creates a control sequence whose `cmd` is [`math_given`];
//! and the corresponding `chr` is the character code or math code. A `\countdef`
//! or `\dimendef` or `\skipdef` or `\muskipdef` creates a control
//! sequence whose `cmd` is [`assign_int`] or … or [`assign_mu_glue`], and the
//! corresponding `chr` is the [`eqtb`] location of the internal register in question.
//!
//! ## §1409
//!
//! We temporarily define `p` to be [`relax`], so that an occurrence of `p`
//! while scanning the definition will simply stop the scanning instead of
//! producing an “undefined control sequence” error or expanding the
//! previous meaning.  This allows, for instance, ‘`\chardef\foo=123\foo`’.
//!
//! ## §1411
//!
//! The token-list parameters, `\output` and `\everypar`, etc., receive
//! their values in the following way. (For safety’s sake, we place an
//! enclosing pair of braces around an `\output` list.)
//!
//! ## §1413
//!
//! Similar routines are used to assign values to the numeric parameters.
//!
//! ## §1415
//!
//! The various character code tables are changed by the [`def_code`] commands,
//! and the font families are declared by [`def_family`].
//!
//! ## §1417
//!
//! The different types of code values have different legal ranges; the
//! following program is careful to check each case properly.
//!
//! ## §1420
//!
//! Next we consider changes to TeX’s numeric registers.
//!
//! ## §1422
//!
//! Here we use the fact that the consecutive codes `int_val..mu_val` and
//! `assign_int..assign_mu_glue` correspond to each other nicely.
//!
//! ## §1426
//!
//! The processing of boxes is somewhat different, because we may need
//! to scan and create an entire box before we actually change the value of the old
//! one.
//!
//! ## §1427
//!
//! The [`space_factor`] or [`prev_depth`] settings are changed when a [`set_aux`]
//! command is sensed. Similarly, [`prev_graf`] is changed in the presence of
//! [`set_prev_graf`], and [`dead_cycles`] or [`insert_penalties`] in the presence of
//! [`set_page_int`]. These definitions are always global.
//!
//! When some dimension of a box register is changed, the change isn’t exactly
//! global; but TeX does not look at the `\global` switch.
//!
//! ## §1433
//!
//! Paragraph shapes are set up in the obvious way.
//!
//! ## §1434
//!
//! Here’s something that isn’t quite so obvious. It guarantees that
//! [`info(par_shape_ptr)`] can hold any positive `n` for which [`get_node(2*n+1)`]
//! doesn’t overflow the memory capacity.
//!
//! ## §1435
//!
//! New hyphenation data is loaded by the [`hyph_data`] command.
//!
//! ## §1438
//!
//! All of TeX’s parameters are kept in [`eqtb`] except the font information,
//! the interaction mode, and the hyphenation tables; these are strictly global.
//!
//! ## §1441
//!
//! Here is where the information for a new font gets loaded.
//!
//! ## §1445
//!
//! When the user gives a new identifier to a font that was previously loaded,
//! the new name becomes the font identifier of record. Font names ‘`xyz`’ and
//! ‘`XYZ`’ are considered to be different.
//!
//! ## §1451
//!
//! The `\afterassignment` command puts a token into the global
//! variable [`after_token`]. This global variable is examined just after
//! every assignment has been performed.
//!
//! ## §1457
//!
//! Files for `\read` are opened and closed by the [`in_stream`] command.
//!
//! ## §1461
//!
//! The user can issue messages to the terminal, regardless of the
//! current mode.
//!
//! ## §1466
//!
//! If `\errmessage` occurs often in [`scroll_mode`], without user-defined
//! `\errhelp`, we don’t want to give a long help message each time. So we
//! give a verbose explanation only once.
//!
//! ## §1470
//!
//! The `\uppercase` and `\lowercase` commands are implemented by
//! building a token list and then changing the cases of the letters in it.
//!
//! ## §1474
//!
//! When the case of a `chr_code` changes, we don’t change the `cmd`.
//! We also change active characters, using the fact that
//! `cs_token_flag+active_base` is a multiple of 256.
//!
//! ## §1475
//!
//! We come finally to the last pieces missing from [`main_control`], namely the
//! ‘`\show`’ commands that are useful when debugging.
//!
//! [`after_token`]: field@crate::build::control::MainControl::after_token
//! [`assign_int`]: crate::commands::ASSIGN_INT
//! [`assign_mu_glue`]: crate::commands::ASSIGN_MU_GLUE
//! [`char_given`]: crate::commands::CHAR_GIVEN
//! [`cur_chr`]: field@crate::input::Input::cur_chr
//! [`dead_cycles`]: field@crate::dvi::ship::DviWriter::dead_cycles
//! [`def`]: crate::commands::DEF
//! [`def_code`]: crate::commands::DEF_CODE
//! [`def_family`]: crate::commands::DEF_FAMILY
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`get_node(2*n+1)`]: crate::Tex::get_node
//! [`hyph_data`]: crate::commands::HYPH_DATA
//! [`in_stream`]: crate::commands::IN_STREAM
//! [`info(par_shape_ptr)`]: crate::memory::Memory::info
//! [`insert_penalties`]: field@crate::page::PageBuilder::insert_penalties
//! [`let`]: crate::commands::LET
//! [`main_control`]: crate::Tex::main_control
//! [`math_given`]: crate::commands::MATH_GIVEN
//! [`prefixed_command`]: crate::Tex::prefixed_command
//! [`prev_depth`]: crate::modes::SemanticNest::prev_depth
//! [`prev_graf`]: crate::modes::SemanticNest::prev_graf
//! [`relax`]: crate::commands::RELAX
//! [`scroll_mode`]: crate::errors::SCROLL_MODE
//! [`set_aux`]: crate::commands::SET_AUX
//! [`set_page_int`]: crate::commands::SET_PAGE_INT
//! [`set_prev_graf`]: crate::modes::SemanticNest::set_prev_graf
//! [`space_factor`]: crate::modes::SemanticNest::space_factor

use crate::Tex;
use crate::config::{FONT_BASE, MAX_PRINT_LINE, MEM_BOT, POOL_SIZE};
use crate::system::External;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::print::{NEW_STRING, NO_PRINT, Selector, TERM_AND_LOG, TERM_ONLY};
use crate::errors::{BATCH_MODE, ERROR_STOP_MODE, Exit, Interaction};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::{NORMAL, Type};
use crate::memory::tokens::{PROTECTED_TOKEN, SPACE_TOKEN};
use crate::commands::*;
use crate::modes::VMODE;
use crate::equivalents::*;
use crate::input::BACKED_UP;
use crate::input::files::a_close;
use crate::input::conditionals::FI_CODE;
use crate::input::scan::{CurValLevel, DIMEN_VAL, GLUE_VAL, INT_VAL, MU_VAL, Scanner, TOK_VAL};
use crate::input::toks::{CLOSED, JUST_OPEN};
use crate::fonts::InternalFontNumber;
use crate::etex::{SHOW_GROUPS, SHOW_IFS};
use pascal_rt::{odd, take};

/// [`shorthand_def`] for `\chardef`.
///
/// §1407
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const CHAR_DEF_CODE: i32 = 0;

/// [`shorthand_def`] for `\countdef`.
///
/// §1407
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const COUNT_DEF_CODE: i32 = 2;

/// [`shorthand_def`] for `\dimendef`.
///
/// §1407
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const DIMEN_DEF_CODE: i32 = 3;

/// [`shorthand_def`] for `\mathchardef`.
///
/// §1407
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const MATH_CHAR_DEF_CODE: i32 = 1;

/// [`shorthand_def`] for `\muskipdef`.
///
/// §1407
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const MU_SKIP_DEF_CODE: i32 = 5;

/// `\showbox`.
///
/// §1476
pub const SHOW_BOX_CODE: i32 = 1;

/// `\show`.
///
/// §1476
pub const SHOW_CODE: i32 = 0;

/// `\showlists`.
///
/// §1476
pub const SHOW_LISTS_CODE: i32 = 3;

/// `\showthe`.
///
/// §1476
pub const SHOW_THE_CODE: i32 = 2;

/// [`shorthand_def`] for `\skipdef`.
///
/// §1407
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const SKIP_DEF_CODE: i32 = 4;

/// [`shorthand_def`] for `\toksdef`.
///
/// §1407
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const TOKS_DEF_CODE: i32 = 6;

impl Scanner {
    /// When a glue register or parameter becomes zero, it will always point to
    /// `zero_glue` because of the following procedure. (Exception: The tabskip
    /// glue isn’t trapped while preambles are being scanned.)
    ///
    /// §1414
    pub fn trap_zero_glue(&mut self, memory: &mut Memory) {
        if memory.width(Pointer(self.cur_val)) == 0
            && memory.stretch(Pointer(self.cur_val)) == 0
            && memory.shrink(Pointer(self.cur_val)) == 0
        {
            memory
                .set_glue_ref_count(
                    Pointer(MEM_BOT),
                    memory.glue_ref_count(Pointer(MEM_BOT)) + 1,
                );
            memory.delete_glue_ref(Pointer(self.cur_val));
            self.cur_val = MEM_BOT;
        }
    }
}

/// # Assignments, definitions and the other commands of every mode
///
/// See [`equivalents::assign`](crate::equivalents::assign).
impl Tex {
    /// When a control sequence is to be defined, by `\def` or `\let` or
    /// something similar, the `get_r_token` routine will substitute a special
    /// control sequence for a token that is not redefinable.
    ///
    /// §1400
    pub fn get_r_token(&mut self) -> Result<(), Exit> {
        'l20_loop: loop {
            loop {
                self.get_token()?;
                if self.input.cur_tok != SPACE_TOKEN {
                    break;
                }
            };
            if self.input.cur_cs == 0 || self.input.cur_cs > FROZEN_CONTROL_SEQUENCE {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1594, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 5;
                self.errors.help_line[4] = StrNumber(1595);
                self.errors.help_line[3] = StrNumber(1596);
                self.errors.help_line[2] = StrNumber(1597);
                self.errors.help_line[1] = StrNumber(1598);
                self.errors.help_line[0] = StrNumber(1599);
                if self.input.cur_cs == 0 {
                    self.back_input()?;
                }
                self.input.cur_tok = 619609;
                self.ins_error()?;
                continue 'l20_loop;
            }
            break 'l20_loop;
        };
        Ok(())
    }

    /// We use the fact that `register<advance<multiply<divide`.
    ///
    /// §1421
    pub fn do_register_command(&mut self, mut a: i32) -> Result<(), Exit> {
        let mut l: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut p: CurValLevel = CurValLevel(0);
        let mut e: bool = false;
        let mut w: i32 = 0;
        'l40: {
            q = Pointer(self.input.cur_cmd.0);
            e = false;
            if q.0 != REGISTER.0 {
                self.get_x_token()?;
                if self.input.cur_cmd >= ASSIGN_INT
                    && self.input.cur_cmd <= ASSIGN_MU_GLUE
                {
                    l = Pointer(self.input.cur_chr);
                    p = CurValLevel(self.input.cur_cmd.0 - ASSIGN_INT.0);
                    break 'l40;
                }
                if self.input.cur_cmd != REGISTER {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(775, &mut self.equivalents, &mut self.strings);
                    self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
                    self.printer.print(776, &mut self.equivalents, &mut self.strings);
                    self.print_cmd_chr(CurCmd(q.0), 0);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1620);
                    self.error()?;
                    return Ok(());
                }
            }
            if self.input.cur_chr < MEM_BOT || self.input.cur_chr > 19 {
                l = Pointer(self.input.cur_chr);
                p = self.memory.sa_type(l);
                e = true;
            } else {
                p = CurValLevel(self.input.cur_chr);
                self.scan_register_num()?;
                if self.scanner.cur_val > 255 {
                    self.find_sa_element(p, self.scanner.cur_val, true)?;
                    l = self.etex.cur_ptr;
                    e = true;
                } else {
                    match p {
                        INT_VAL => {
                            l = Pointer(self.scanner.cur_val + COUNT_BASE);
                        }
                        DIMEN_VAL => {
                            l = Pointer(self.scanner.cur_val + SCALED_BASE);
                        }
                        GLUE_VAL => {
                            l = Pointer(self.scanner.cur_val + SKIP_BASE);
                        }
                        MU_VAL => {
                            l = Pointer(self.scanner.cur_val + MU_SKIP_BASE);
                        }
                        _ => {}
                    };
                };
            };
        };
        if p < GLUE_VAL {
            if e {
                w = self.memory.sa_int(l);
            } else {
                w = self.equivalents.eqtb[(l.0 - 1) as usize].int();
            };
        } else if e {
            s = self.memory.sa_ptr(l);
        } else {
            s = Pointer(self.equivalents.equiv(l.0));
        };
        if q.0 == REGISTER.0 {
            self.scan_optional_equals()?;
        } else if self.scan_keyword(StrNumber(1616))? {}
        self.arith.arith_error = false;
        if q < MULTIPLY {
            if p < GLUE_VAL {
                if p == INT_VAL {
                    self.scan_int()?;
                } else {
                    self.scan_dimen(false, false, false)?;
                };
                if q.0 == ADVANCE.0 {
                    self.scanner.cur_val += w;
                }
            } else {
                self.scan_glue(p)?;
                if q.0 == ADVANCE.0 {
                    q = self.new_spec(Pointer(self.scanner.cur_val))?;
                    r = s;
                    self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
                    self.memory
                        .set_width(q, self.memory.width(q) + self.memory.width(r));
                    if self.memory.stretch(q) == 0 {
                        self.memory.set_type(q, Type(NORMAL));
                    }
                    if self.memory.type_(q) == self.memory.type_(r) {
                        self.memory
                            .set_stretch(
                                q,
                                self.memory.stretch(q) + self.memory.stretch(r),
                            );
                    } else if self.memory.type_(q) < self.memory.type_(r)
                        && self.memory.stretch(r) != 0
                    {
                        self.memory.set_stretch(q, self.memory.stretch(r));
                        self.memory.set_type(q, self.memory.type_(r));
                    }
                    if self.memory.shrink(q) == 0 {
                        self.memory.set_subtype(q, NORMAL);
                    }
                    if self.memory.subtype(q) == self.memory.subtype(r) {
                        self.memory
                            .set_shrink(
                                q,
                                self.memory.shrink(q) + self.memory.shrink(r),
                            );
                    } else if self.memory.subtype(q) < self.memory.subtype(r)
                        && self.memory.shrink(r) != 0
                    {
                        self.memory.set_shrink(q, self.memory.shrink(r));
                        self.memory.set_subtype(q, self.memory.subtype(r));
                    }
                    self.scanner.cur_val = q.0;
                }
            };
        } else {
            self.scan_int()?;
            if p < GLUE_VAL {
                if q == MULTIPLY {
                    if p == INT_VAL {
                        self.scanner.cur_val = self
                            .arith
                            .mult_and_add(
                                w,
                                Scaled(self.scanner.cur_val),
                                Scaled(0),
                                Scaled(2147483647),
                            )
                            .0;
                    } else {
                        self.scanner.cur_val = self
                            .arith
                            .mult_and_add(
                                w,
                                Scaled(self.scanner.cur_val),
                                Scaled(0),
                                Scaled(1073741823),
                            )
                            .0;
                    };
                } else {
                    self.scanner.cur_val = self
                        .arith
                        .x_over_n(Scaled(w), self.scanner.cur_val)
                        .0;
                };
            } else {
                r = self.new_spec(s)?;
                if q == MULTIPLY {
                    let t0 = self
                        .arith
                        .mult_and_add(
                            self.memory.width(s).0,
                            Scaled(self.scanner.cur_val),
                            Scaled(0),
                            Scaled(1073741823),
                        );
                    self.memory.set_width(r, t0);
                    let t1 = self
                        .arith
                        .mult_and_add(
                            self.memory.stretch(s).0,
                            Scaled(self.scanner.cur_val),
                            Scaled(0),
                            Scaled(1073741823),
                        );
                    self.memory.set_stretch(r, t1);
                    let t2 = self
                        .arith
                        .mult_and_add(
                            self.memory.shrink(s).0,
                            Scaled(self.scanner.cur_val),
                            Scaled(0),
                            Scaled(1073741823),
                        );
                    self.memory.set_shrink(r, t2);
                } else {
                    let t3 = self
                        .arith
                        .x_over_n(self.memory.width(s), self.scanner.cur_val);
                    self.memory.set_width(r, t3);
                    let t4 = self
                        .arith
                        .x_over_n(self.memory.stretch(s), self.scanner.cur_val);
                    self.memory.set_stretch(r, t4);
                    let t5 = self
                        .arith
                        .x_over_n(self.memory.shrink(s), self.scanner.cur_val);
                    self.memory.set_shrink(r, t5);
                };
                self.scanner.cur_val = r.0;
            };
        };
        if self.arith.arith_error {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1617, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(1618);
            self.errors.help_line[0] = StrNumber(1619);
            if p >= GLUE_VAL {
                self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
            }
            self.error()?;
            return Ok(());
        }
        if p < GLUE_VAL {
            if e {
                if a >= 4 {
                    self.gsa_w_def(l, self.scanner.cur_val)?;
                } else {
                    self.sa_w_def(l, self.scanner.cur_val)?;
                };
            } else if a >= 4 {
                self.geq_word_define(l, self.scanner.cur_val)?;
            } else {
                self.eq_word_define(l, self.scanner.cur_val)?;
            };
        } else {
            self.scanner.trap_zero_glue(&mut self.memory);
            if e {
                if a >= 4 {
                    self.gsa_def(l, Pointer(self.scanner.cur_val))?;
                } else {
                    self.sa_def(l, Pointer(self.scanner.cur_val))?;
                };
            } else if a >= 4 {
                self.geq_define(l, GLUE_REF, self.scanner.cur_val)?;
            } else {
                self.eq_define(l, GLUE_REF, self.scanner.cur_val)?;
            };
        };
        Ok(())
    }

    /// §1428
    pub fn alter_aux(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        if self.input.cur_chr != (self.modes.mode()).abs() {
            self.report_illegal_case()?;
        } else {
            c = self.input.cur_chr;
            self.scan_optional_equals()?;
            if c == VMODE {
                self.scan_dimen(false, false, false)?;
                self.modes.set_prev_depth(self.scanner.cur_val);
            } else {
                self.scan_int()?;
                if self.scanner.cur_val <= 0 || self.scanner.cur_val > 32767 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1623, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1624);
                    self.int_error(self.scanner.cur_val)?;
                } else {
                    self.modes.set_space_factor(self.scanner.cur_val);
                };
            };
        };
        Ok(())
    }

    /// §1429
    pub fn alter_prev_graf(&mut self) -> Result<(), Exit> {
        let mut p: i32 = 0;
        self.modes.nest[self.modes.nest_ptr as usize] = self.modes.cur_list;
        p = self.modes.nest_ptr;
        while (self.modes.nest[p as usize].mode_field).abs() != VMODE {
            p -= 1;
        }
        self.scan_optional_equals()?;
        self.scan_int()?;
        if self.scanner.cur_val < 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1358, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(603), &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = StrNumber(1625);
            self.int_error(self.scanner.cur_val)?;
        } else {
            self.modes.nest[p as usize].pg_field = self.scanner.cur_val;
            self.modes.cur_list = self.modes.nest[self.modes.nest_ptr as usize];
        };
        Ok(())
    }

    /// §1430
    pub fn alter_page_so_far(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        c = self.input.cur_chr;
        self.scan_optional_equals()?;
        self.scan_dimen(false, false, false)?;
        self.page.page_so_far[c as usize] = Scaled(self.scanner.cur_val);
        Ok(())
    }

    /// §1431
    pub fn alter_integer(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        c = self.input.cur_chr;
        self.scan_optional_equals()?;
        self.scan_int()?;
        if c == 0 {
            self.dvi.dead_cycles = self.scanner.cur_val;
        } else if c == 2 {
            if self.scanner.cur_val < BATCH_MODE.0
                || self.scanner.cur_val > ERROR_STOP_MODE.0
            {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1996, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1997);
                self.errors.help_line[0] = StrNumber(1998);
                self.int_error(self.scanner.cur_val)?;
            } else {
                self.input.cur_chr = self.scanner.cur_val;
                self.new_interaction();
            };
        } else {
            self.page.insert_penalties = self.scanner.cur_val;
        };
        Ok(())
    }

    /// §1432
    pub fn alter_box_dimen(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        let mut b: Pointer = Pointer(0);
        c = self.input.cur_chr;
        self.scan_register_num()?;
        if self.scanner.cur_val < 256 {
            b = self.equivalents.box_(self.scanner.cur_val);
        } else {
            self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
            if self.etex.cur_ptr == 0 {
                b = Pointer(0);
            } else {
                b = self.memory.sa_ptr(self.etex.cur_ptr);
            };
        };
        self.scan_optional_equals()?;
        self.scan_dimen(false, false, false)?;
        if b != 0 {
            self.memory.mem[(b + c).index()].set_int(self.scanner.cur_val);
        }
        Ok(())
    }

    /// §1442
    pub fn new_font(&mut self, mut a: i32) -> Result<(), Exit> {
        let mut u: Pointer = Pointer(0);
        let mut s: Scaled = Scaled(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut t: StrNumber = StrNumber(0);
        let mut old_setting: Selector = Selector(0);
        let mut flushable_string: StrNumber = StrNumber(0);
        'l50: {
            if self.files.job_name == 0 {
                self.open_log_file()?;
            }
            self.get_r_token()?;
            u = self.input.cur_cs;
            if u >= HASH_BASE {
                t = self.equivalents.text(u);
            } else if u >= SINGLE_BASE {
                if u == NULL_CS {
                    t = StrNumber(1085);
                } else {
                    t = StrNumber((u - SINGLE_BASE).0);
                };
            } else {
                old_setting = self.printer.selector;
                self.printer.selector = NEW_STRING;
                self.printer.print(1085, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print(
                        (u - ACTIVE_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.selector = old_setting;
                if self.strings.pool_ptr + 1 > POOL_SIZE {
                    return Err(
                        Exit::Overflow(
                            StrNumber(259),
                            POOL_SIZE - self.strings.init_pool_ptr.0,
                        ),
                    );
                }
                t = self.strings.make_string()?;
            };
            if a >= 4 {
                self.geq_define(u, SET_FONT, FONT_BASE)?;
            } else {
                self.eq_define(u, SET_FONT, FONT_BASE)?;
            };
            self.scan_optional_equals()?;
            self.scan_file_name()?;
            self.files.name_in_progress = true;
            if self.scan_keyword(StrNumber(1639))? {
                self.scan_dimen(false, false, false)?;
                s = Scaled(self.scanner.cur_val);
                if s <= 0 || s >= 134217728 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1641, &mut self.equivalents, &mut self.strings);
                    self.equivalents
                        .print_scaled(s, &mut self.printer, &mut self.strings);
                    self.printer.print(1642, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1643);
                    self.errors.help_line[0] = StrNumber(1644);
                    self.error()?;
                    s = Scaled(655360);
                }
            } else if self.scan_keyword(StrNumber(1640))? {
                self.scan_int()?;
                s = Scaled(-self.scanner.cur_val);
                if self.scanner.cur_val <= 0 || self.scanner.cur_val > 32768 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(627, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(628);
                    self.int_error(self.scanner.cur_val)?;
                    s = Scaled(-1000);
                }
            } else {
                s = Scaled(-1000);
            };
            self.files.name_in_progress = false;
            flushable_string = self.strings.str_ptr - 1;
            for i0 in 1..=self.fonts.font_ptr.0 {
                f = InternalFontNumber(i0);
                if self
                    .strings
                    .str_eq_str(self.fonts.font_name[f.index()], self.files.cur_name)
                    && self
                        .strings
                        .str_eq_str(self.fonts.font_area[f.index()], self.files.cur_area)
                {
                    if self.files.cur_name == flushable_string {
                        self.strings.str_ptr -= 1;
                        self.strings.pool_ptr = self
                            .strings
                            .str_start[self.strings.str_ptr.index()];
                        self.files.cur_name = self.fonts.font_name[f.index()];
                    }
                    if s > 0 {
                        if s == self.fonts.font_size[f.index()] {
                            break 'l50;
                        }
                    } else if self.fonts.font_size[f.index()].0
                        == self
                            .arith
                            .xn_over_d(self.fonts.font_dsize[f.index()], (-s).0, 1000)
                            .0
                    {
                        break 'l50;
                    }
                }
            }
            f = self.read_font_info(u, self.files.cur_name, self.files.cur_area, s)?;
        };
        if a >= 4 {
            self.geq_define(u, SET_FONT, f.0)?;
        } else {
            self.eq_define(u, SET_FONT, f.0)?;
        };
        self.equivalents.eqtb[((FONT_ID_BASE + f).0 - 1) as usize] = self
            .equivalents
            .eqtb[(u.0 - 1) as usize];
        self.equivalents.set_font_id_text(f, t);
        Ok(())
    }

    /// §1450
    pub fn new_interaction(&mut self) {
        self.printer.print_ln();
        self.errors.interaction = Interaction(self.input.cur_chr);
        if self.errors.interaction == BATCH_MODE {
            self.printer.selector = NO_PRINT;
        } else {
            self.printer.selector = TERM_ONLY;
        };
        if self.files.log_opened {
            self.printer.selector = Selector(self.printer.selector.0 + 2);
        }
    }

    /// If the user says, e.g., ‘`\global\global`’, the redundancy is
    /// silently accepted.
    ///
    /// §1396
    pub fn prefixed_command(&mut self) -> Result<(), Exit> {
        let mut a: i32 = 0;
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut e: bool = false;
        'l30: {
            a = 0;
            while self.input.cur_cmd == PREFIX {
                if !odd(a / self.input.cur_chr) {
                    a += self.input.cur_chr;
                }
                loop {
                    self.get_x_token()?;
                    if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                        break;
                    }
                };
                if self.input.cur_cmd <= MAX_NON_PREFIXED_COMMAND {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1586, &mut self.equivalents, &mut self.strings);
                    self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
                    self.printer
                        .print_char(39, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1587);
                    if self.etex.etex_ex() {
                        self.errors.help_line[0] = StrNumber(1588);
                    }
                    self.back_error()?;
                    return Ok(());
                }
                if self.equivalents.tracing_commands() > 2 {
                    if self.etex.etex_ex() {
                        self.show_cur_cmd_chr();
                    }
                }
            }
            if a >= 8 {
                j = PROTECTED_TOKEN;
                a -= 8;
            } else {
                j = 0;
            };
            if self.input.cur_cmd != DEF && (a % 4 != 0 || j != 0) {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(775, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(1578),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(1589, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(1579),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = StrNumber(1590);
                if self.etex.etex_ex() {
                    self.errors.help_line[0] = StrNumber(1591);
                    self.printer.print(1589, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_esc(
                            StrNumber(1592),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
                self.printer.print(1593, &mut self.equivalents, &mut self.strings);
                self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
                self.printer.print_char(39, &mut self.equivalents, &mut self.strings);
                self.error()?;
            }
            if self.equivalents.global_defs() != 0 {
                if self.equivalents.global_defs() < 0 {
                    if a >= 4 {
                        a -= 4;
                    }
                } else if !(a >= 4) {
                    a += 4;
                }
            }
            match self.input.cur_cmd {
                SET_FONT => {
                    if a >= 4 {
                        self.geq_define(
                            Pointer(CUR_FONT_LOC),
                            DATA,
                            self.input.cur_chr,
                        )?;
                    } else {
                        self.eq_define(Pointer(CUR_FONT_LOC), DATA, self.input.cur_chr)?;
                    };
                }
                DEF => {
                    if odd(self.input.cur_chr) && !(a >= 4)
                        && self.equivalents.global_defs() >= 0
                    {
                        a += 4;
                    }
                    e = self.input.cur_chr >= 2;
                    self.get_r_token()?;
                    p = self.input.cur_cs;
                    q = self.scan_toks(true, e)?;
                    if j != 0 {
                        q = self.get_avail()?;
                        self.memory.set_info(q, j);
                        self.memory.set_link(q, self.memory.link(self.input.def_ref));
                        self.memory.set_link(self.input.def_ref, q);
                    }
                    if a >= 4 {
                        self.geq_define(
                            p,
                            CurCmd(CALL.0 + a % 4),
                            self.input.def_ref.0,
                        )?;
                    } else {
                        self.eq_define(p, CurCmd(CALL.0 + a % 4), self.input.def_ref.0)?;
                    };
                }
                LET => {
                    n = self.input.cur_chr;
                    self.get_r_token()?;
                    p = self.input.cur_cs;
                    if n == NORMAL {
                        loop {
                            self.get_token()?;
                            if self.input.cur_cmd != SPACER {
                                break;
                            }
                        };
                        if self.input.cur_tok == 3133 {
                            self.get_token()?;
                            if self.input.cur_cmd == SPACER {
                                self.get_token()?;
                            }
                        }
                    } else {
                        self.get_token()?;
                        q = Pointer(self.input.cur_tok);
                        self.get_token()?;
                        self.back_input()?;
                        self.input.cur_tok = q.0;
                        self.back_input()?;
                    };
                    if self.input.cur_cmd >= CALL {
                        self.memory
                            .set_token_ref_count(
                                self.input.cur_chr,
                                self.memory.token_ref_count(self.input.cur_chr) + 1,
                            );
                    } else if self.input.cur_cmd == REGISTER
                        || self.input.cur_cmd == TOKS_REGISTER
                    {
                        if self.input.cur_chr < MEM_BOT || self.input.cur_chr > 19 {
                            self.memory
                                .set_sa_ref(
                                    Pointer(self.input.cur_chr),
                                    self.memory.sa_ref(Pointer(self.input.cur_chr)) + 1,
                                );
                        }
                    }
                    if a >= 4 {
                        self.geq_define(p, self.input.cur_cmd, self.input.cur_chr)?;
                    } else {
                        self.eq_define(p, self.input.cur_cmd, self.input.cur_chr)?;
                    };
                }
                SHORTHAND_DEF => {
                    n = self.input.cur_chr;
                    self.get_r_token()?;
                    p = self.input.cur_cs;
                    if a >= 4 {
                        self.geq_define(p, RELAX, 256)?;
                    } else {
                        self.eq_define(p, RELAX, 256)?;
                    };
                    self.scan_optional_equals()?;
                    match n {
                        CHAR_DEF_CODE => {
                            self.scan_char_num()?;
                            if a >= 4 {
                                self.geq_define(p, CHAR_GIVEN, self.scanner.cur_val)?;
                            } else {
                                self.eq_define(p, CHAR_GIVEN, self.scanner.cur_val)?;
                            };
                        }
                        MATH_CHAR_DEF_CODE => {
                            self.scan_fifteen_bit_int()?;
                            if a >= 4 {
                                self.geq_define(p, MATH_GIVEN, self.scanner.cur_val)?;
                            } else {
                                self.eq_define(p, MATH_GIVEN, self.scanner.cur_val)?;
                            };
                        }
                        _ => {
                            self.scan_register_num()?;
                            if self.scanner.cur_val > 255 {
                                j = n - COUNT_DEF_CODE;
                                if j > MU_VAL.0 {
                                    j = TOK_VAL.0;
                                }
                                self.find_sa_element(
                                    CurValLevel(j),
                                    self.scanner.cur_val,
                                    true,
                                )?;
                                self.memory
                                    .set_sa_ref(
                                        self.etex.cur_ptr,
                                        self.memory.sa_ref(self.etex.cur_ptr) + 1,
                                    );
                                if j == TOK_VAL.0 {
                                    j = TOKS_REGISTER.0;
                                } else {
                                    j = REGISTER.0;
                                };
                                if a >= 4 {
                                    self.geq_define(p, CurCmd(j), self.etex.cur_ptr.0)?;
                                } else {
                                    self.eq_define(p, CurCmd(j), self.etex.cur_ptr.0)?;
                                };
                            } else {
                                match n {
                                    COUNT_DEF_CODE => {
                                        if a >= 4 {
                                            self.geq_define(
                                                p,
                                                ASSIGN_INT,
                                                COUNT_BASE + self.scanner.cur_val,
                                            )?;
                                        } else {
                                            self.eq_define(
                                                p,
                                                ASSIGN_INT,
                                                COUNT_BASE + self.scanner.cur_val,
                                            )?;
                                        };
                                    }
                                    DIMEN_DEF_CODE => {
                                        if a >= 4 {
                                            self.geq_define(
                                                p,
                                                ASSIGN_DIMEN,
                                                SCALED_BASE + self.scanner.cur_val,
                                            )?;
                                        } else {
                                            self.eq_define(
                                                p,
                                                ASSIGN_DIMEN,
                                                SCALED_BASE + self.scanner.cur_val,
                                            )?;
                                        };
                                    }
                                    SKIP_DEF_CODE => {
                                        if a >= 4 {
                                            self.geq_define(
                                                p,
                                                ASSIGN_GLUE,
                                                SKIP_BASE + self.scanner.cur_val,
                                            )?;
                                        } else {
                                            self.eq_define(
                                                p,
                                                ASSIGN_GLUE,
                                                SKIP_BASE + self.scanner.cur_val,
                                            )?;
                                        };
                                    }
                                    MU_SKIP_DEF_CODE => {
                                        if a >= 4 {
                                            self.geq_define(
                                                p,
                                                ASSIGN_MU_GLUE,
                                                MU_SKIP_BASE + self.scanner.cur_val,
                                            )?;
                                        } else {
                                            self.eq_define(
                                                p,
                                                ASSIGN_MU_GLUE,
                                                MU_SKIP_BASE + self.scanner.cur_val,
                                            )?;
                                        };
                                    }
                                    TOKS_DEF_CODE => {
                                        if a >= 4 {
                                            self.geq_define(
                                                p,
                                                ASSIGN_TOKS,
                                                TOKS_BASE + self.scanner.cur_val,
                                            )?;
                                        } else {
                                            self.eq_define(
                                                p,
                                                ASSIGN_TOKS,
                                                TOKS_BASE + self.scanner.cur_val,
                                            )?;
                                        };
                                    }
                                    _ => {}
                                };
                            };
                        }
                    };
                }
                READ_TO_CS => {
                    j = self.input.cur_chr;
                    self.scan_int()?;
                    n = self.scanner.cur_val;
                    if !self.scan_keyword(StrNumber(1234))? {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1477, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(1610);
                        self.errors.help_line[0] = StrNumber(1611);
                        self.error()?;
                    }
                    self.get_r_token()?;
                    p = self.input.cur_cs;
                    self.read_toks(n, p, j)?;
                    if a >= 4 {
                        self.geq_define(p, CALL, self.scanner.cur_val)?;
                    } else {
                        self.eq_define(p, CALL, self.scanner.cur_val)?;
                    };
                }
                TOKS_REGISTER | ASSIGN_TOKS => {
                    q = self.input.cur_cs;
                    e = false;
                    if self.input.cur_cmd == TOKS_REGISTER {
                        if self.input.cur_chr == MEM_BOT {
                            self.scan_register_num()?;
                            if self.scanner.cur_val > 255 {
                                self.find_sa_element(TOK_VAL, self.scanner.cur_val, true)?;
                                self.input.cur_chr = self.etex.cur_ptr.0;
                                e = true;
                            } else {
                                self.input.cur_chr = TOKS_BASE + self.scanner.cur_val;
                            };
                        } else {
                            e = true;
                        };
                    }
                    p = Pointer(self.input.cur_chr);
                    self.scan_optional_equals()?;
                    loop {
                        self.get_x_token()?;
                        if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                            break;
                        }
                    };
                    if self.input.cur_cmd != LEFT_BRACE {
                        if self.input.cur_cmd == TOKS_REGISTER
                            || self.input.cur_cmd == ASSIGN_TOKS
                        {
                            if self.input.cur_cmd == TOKS_REGISTER {
                                if self.input.cur_chr == MEM_BOT {
                                    self.scan_register_num()?;
                                    if self.scanner.cur_val < 256 {
                                        q = Pointer(
                                            self.equivalents.equiv(TOKS_BASE + self.scanner.cur_val),
                                        );
                                    } else {
                                        self.find_sa_element(TOK_VAL, self.scanner.cur_val, false)?;
                                        if self.etex.cur_ptr == 0 {
                                            q = Pointer(0);
                                        } else {
                                            q = self.memory.sa_ptr(self.etex.cur_ptr);
                                        };
                                    };
                                } else {
                                    q = self.memory.sa_ptr(Pointer(self.input.cur_chr));
                                };
                            } else {
                                q = Pointer(self.equivalents.equiv(self.input.cur_chr));
                            };
                            if q == 0 {
                                if e {
                                    if a >= 4 {
                                        self.gsa_def(p, Pointer(0))?;
                                    } else {
                                        self.sa_def(p, Pointer(0))?;
                                    };
                                } else if a >= 4 {
                                    self.geq_define(p, UNDEFINED_CS, 0)?;
                                } else {
                                    self.eq_define(p, UNDEFINED_CS, 0)?;
                                };
                            } else {
                                self.memory
                                    .set_token_ref_count(
                                        q.0,
                                        self.memory.token_ref_count(q.0) + 1,
                                    );
                                if e {
                                    if a >= 4 {
                                        self.gsa_def(p, q)?;
                                    } else {
                                        self.sa_def(p, q)?;
                                    };
                                } else if a >= 4 {
                                    self.geq_define(p, CALL, q.0)?;
                                } else {
                                    self.eq_define(p, CALL, q.0)?;
                                };
                            };
                            break 'l30;
                        }
                    }
                    self.back_input()?;
                    self.input.cur_cs = q;
                    q = self.scan_toks(false, false)?;
                    if self.memory.link(self.input.def_ref) == 0 {
                        if e {
                            if a >= 4 {
                                self.gsa_def(p, Pointer(0))?;
                            } else {
                                self.sa_def(p, Pointer(0))?;
                            };
                        } else if a >= 4 {
                            self.geq_define(p, UNDEFINED_CS, 0)?;
                        } else {
                            self.eq_define(p, UNDEFINED_CS, 0)?;
                        };
                        self.memory.set_link(self.input.def_ref, self.memory.avail);
                        self.memory.avail = self.input.def_ref;
                        self.memory.dyn_used -= 1;
                    } else {
                        if p == OUTPUT_ROUTINE_LOC && !e {
                            let t0 = self.get_avail()?;
                            self.memory.set_link(q, t0);
                            q = self.memory.link(q);
                            self.memory.set_info(q, 637);
                            q = self.get_avail()?;
                            self.memory.set_info(q, 379);
                            self.memory
                                .set_link(q, self.memory.link(self.input.def_ref));
                            self.memory.set_link(self.input.def_ref, q);
                        }
                        if e {
                            if a >= 4 {
                                self.gsa_def(p, self.input.def_ref)?;
                            } else {
                                self.sa_def(p, self.input.def_ref)?;
                            };
                        } else if a >= 4 {
                            self.geq_define(p, CALL, self.input.def_ref.0)?;
                        } else {
                            self.eq_define(p, CALL, self.input.def_ref.0)?;
                        };
                    };
                }
                ASSIGN_INT => {
                    p = Pointer(self.input.cur_chr);
                    self.scan_optional_equals()?;
                    self.scan_int()?;
                    if a >= 4 {
                        self.geq_word_define(p, self.scanner.cur_val)?;
                    } else {
                        self.eq_word_define(p, self.scanner.cur_val)?;
                    };
                }
                ASSIGN_DIMEN => {
                    p = Pointer(self.input.cur_chr);
                    self.scan_optional_equals()?;
                    self.scan_dimen(false, false, false)?;
                    if a >= 4 {
                        self.geq_word_define(p, self.scanner.cur_val)?;
                    } else {
                        self.eq_word_define(p, self.scanner.cur_val)?;
                    };
                }
                ASSIGN_GLUE | ASSIGN_MU_GLUE => {
                    p = Pointer(self.input.cur_chr);
                    n = self.input.cur_cmd.0;
                    self.scan_optional_equals()?;
                    if n == ASSIGN_MU_GLUE.0 {
                        self.scan_glue(MU_VAL)?;
                    } else {
                        self.scan_glue(GLUE_VAL)?;
                    };
                    self.scanner.trap_zero_glue(&mut self.memory);
                    if a >= 4 {
                        self.geq_define(p, GLUE_REF, self.scanner.cur_val)?;
                    } else {
                        self.eq_define(p, GLUE_REF, self.scanner.cur_val)?;
                    };
                }
                DEF_CODE => {
                    if self.input.cur_chr == CAT_CODE_BASE {
                        n = MAX_CHAR_CODE;
                    } else if self.input.cur_chr == MATH_CODE_BASE {
                        n = 32768;
                    } else if self.input.cur_chr == SF_CODE_BASE {
                        n = 32767;
                    } else if self.input.cur_chr == DEL_CODE_BASE {
                        n = 16777215;
                    } else {
                        n = 255;
                    };
                    p = Pointer(self.input.cur_chr);
                    self.scan_char_num()?;
                    p += self.scanner.cur_val;
                    self.scan_optional_equals()?;
                    self.scan_int()?;
                    if self.scanner.cur_val < 0 && p < DEL_CODE_BASE
                        || self.scanner.cur_val > n
                    {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1612, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int(
                                self.scanner.cur_val,
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if p < DEL_CODE_BASE {
                            self.printer
                                .print(1613, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.printer
                                .print(1614, &mut self.equivalents, &mut self.strings);
                        };
                        self.printer
                            .print_int(n, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = StrNumber(1615);
                        self.error()?;
                        self.scanner.cur_val = 0;
                    }
                    if p < MATH_CODE_BASE {
                        if a >= 4 {
                            self.geq_define(p, DATA, self.scanner.cur_val)?;
                        } else {
                            self.eq_define(p, DATA, self.scanner.cur_val)?;
                        };
                    } else if p < DEL_CODE_BASE {
                        if a >= 4 {
                            self.geq_define(p, DATA, self.scanner.cur_val)?;
                        } else {
                            self.eq_define(p, DATA, self.scanner.cur_val)?;
                        };
                    } else if a >= 4 {
                        self.geq_word_define(p, self.scanner.cur_val)?;
                    } else {
                        self.eq_word_define(p, self.scanner.cur_val)?;
                    };
                }
                DEF_FAMILY => {
                    p = Pointer(self.input.cur_chr);
                    self.scan_four_bit_int()?;
                    p += self.scanner.cur_val;
                    self.scan_optional_equals()?;
                    self.scan_font_ident()?;
                    if a >= 4 {
                        self.geq_define(p, DATA, self.scanner.cur_val)?;
                    } else {
                        self.eq_define(p, DATA, self.scanner.cur_val)?;
                    };
                }
                REGISTER | ADVANCE | CurCmd(MULTIPLY) | DIVIDE => {
                    self.do_register_command(a)?;
                }
                SET_BOX => {
                    self.scan_register_num()?;
                    if a >= 4 {
                        n = 1073774592 + self.scanner.cur_val;
                    } else {
                        n = 1073741824 + self.scanner.cur_val;
                    };
                    self.scan_optional_equals()?;
                    if self.errors.set_box_allowed {
                        self.scan_box(n)?;
                    } else {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(770, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_esc(
                                StrNumber(607),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(1621);
                        self.errors.help_line[0] = StrNumber(1622);
                        self.error()?;
                    };
                }
                SET_AUX => {
                    self.alter_aux()?;
                }
                SET_PREV_GRAF => {
                    self.alter_prev_graf()?;
                }
                SET_PAGE_DIMEN => {
                    self.alter_page_so_far()?;
                }
                SET_PAGE_INT => {
                    self.alter_integer()?;
                }
                SET_BOX_DIMEN => {
                    self.alter_box_dimen()?;
                }
                SET_SHAPE => {
                    q = Pointer(self.input.cur_chr);
                    self.scan_optional_equals()?;
                    self.scan_int()?;
                    n = self.scanner.cur_val;
                    if n <= 0 {
                        p = Pointer(0);
                    } else if q > PAR_SHAPE_LOC {
                        n = self.scanner.cur_val / 2 + 1;
                        p = self.get_node(2 * n + 1)?;
                        self.memory.set_info(p, n);
                        n = self.scanner.cur_val;
                        self.memory.mem[(p + 1).index()].set_int(n);
                        for i1 in (p + 2).0..=(p + n + 1).0 {
                            j = i1;
                            self.scan_int()?;
                            self.memory.mem[j as usize].set_int(self.scanner.cur_val);
                        }
                        if !odd(n) {
                            self.memory.mem[(p + n + 2).index()].set_int(0);
                        }
                    } else {
                        p = self.get_node(2 * n + 1)?;
                        self.memory.set_info(p, n);
                        for i2 in 1..=n {
                            j = i2;
                            self.scan_dimen(false, false, false)?;
                            self.memory
                                .mem[(p + 2 * j - 1).index()]
                                .set_int(self.scanner.cur_val);
                            self.scan_dimen(false, false, false)?;
                            self.memory
                                .mem[(p + 2 * j).index()]
                                .set_int(self.scanner.cur_val);
                        }
                    };
                    if a >= 4 {
                        self.geq_define(q, SHAPE_REF, p.0)?;
                    } else {
                        self.eq_define(q, SHAPE_REF, p.0)?;
                    };
                }
                HYPH_DATA => {
                    if self.input.cur_chr == 1 {
                        self.new_patterns()?;
                        break 'l30;
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1626, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 0;
                        self.error()?;
                        loop {
                            self.get_token()?;
                            if self.input.cur_cmd == RIGHT_BRACE {
                                break;
                            }
                        };
                        return Ok(());
                    } else {
                        self.new_hyph_exceptions()?;
                        break 'l30;
                    };
                }
                ASSIGN_FONT_DIMEN => {
                    self.find_font_dimen(true)?;
                    k = self.scanner.cur_val;
                    self.scan_optional_equals()?;
                    self.scan_dimen(false, false, false)?;
                    self.fonts.font_info[k as usize].set_int(self.scanner.cur_val);
                }
                ASSIGN_FONT_INT => {
                    n = self.input.cur_chr;
                    self.scan_font_ident()?;
                    f = InternalFontNumber(self.scanner.cur_val);
                    if n == 6 {
                        self.fonts.set_no_ligatures(f);
                    } else if n < 2 {
                        self.scan_optional_equals()?;
                        self.scan_int()?;
                        if n == 0 {
                            self.fonts.hyphen_char[f.index()] = self.scanner.cur_val;
                        } else {
                            self.fonts.skew_char[f.index()] = self.scanner.cur_val;
                        };
                    } else {
                        self.scan_char_num()?;
                        p = Pointer(self.scanner.cur_val);
                        self.scan_optional_equals()?;
                        self.scan_int()?;
                        match n {
                            2 => {
                                self.pdf_fonts
                                    .set_lp_code(
                                        f,
                                        p,
                                        self.scanner.cur_val,
                                        &mut self.pdf_memory,
                                    )?;
                            }
                            3 => {
                                self.pdf_fonts
                                    .set_rp_code(
                                        f,
                                        p,
                                        self.scanner.cur_val,
                                        &mut self.pdf_memory,
                                    )?;
                            }
                            4 => {
                                self.pdf_fonts
                                    .set_ef_code(
                                        f,
                                        p,
                                        self.scanner.cur_val,
                                        &mut self.pdf_memory,
                                    )?;
                            }
                            5 => {
                                self.fonts.set_tag_code(f, p.0, self.scanner.cur_val);
                            }
                            7 => {
                                self.pdf_fonts
                                    .set_kn_bs_code(
                                        f,
                                        p,
                                        self.scanner.cur_val,
                                        &mut self.pdf_memory,
                                    )?;
                            }
                            8 => {
                                self.pdf_fonts
                                    .set_st_bs_code(
                                        f,
                                        p,
                                        self.scanner.cur_val,
                                        &mut self.pdf_memory,
                                    )?;
                            }
                            9 => {
                                self.pdf_fonts
                                    .set_sh_bs_code(
                                        f,
                                        p,
                                        self.scanner.cur_val,
                                        &mut self.pdf_memory,
                                    )?;
                            }
                            10 => {
                                self.pdf_fonts
                                    .set_kn_bc_code(
                                        f,
                                        p,
                                        self.scanner.cur_val,
                                        &mut self.pdf_memory,
                                    )?;
                            }
                            11 => {
                                self.pdf_fonts
                                    .set_kn_ac_code(
                                        f,
                                        p,
                                        self.scanner.cur_val,
                                        &mut self.pdf_memory,
                                    )?;
                            }
                            _ => {}
                        };
                    };
                }
                DEF_FONT => {
                    self.new_font(a)?;
                }
                LETTERSPACE_FONT => {
                    self.new_letterspaced_font(a)?;
                }
                PDF_COPY_FONT => {
                    self.make_font_copy(a)?;
                }
                SET_INTERACTION => {
                    self.new_interaction();
                }
                _ => {
                    return Err(Exit::Confusion(StrNumber(1585)));
                }
            };
        };
        if self.control.after_token != 0 {
            self.input.cur_tok = self.control.after_token;
            self.back_input()?;
            self.control.after_token = 0;
        }
        Ok(())
    }

    /// Here is a procedure that might be called ‘Get the next non-blank non-relax
    /// non-call non-assignment token’.
    ///
    /// §1455
    pub fn do_assignments(&mut self) -> Result<(), Exit> {
        loop {
            loop {
                self.get_x_token()?;
                if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                    break;
                }
            };
            if self.input.cur_cmd <= MAX_NON_PREFIXED_COMMAND {
                return Ok(());
            }
            self.errors.set_box_allowed = false;
            self.prefixed_command()?;
            self.errors.set_box_allowed = true;
        };
    }

    /// §1460
    pub fn open_or_close_in(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        let mut n: i32 = 0;
        c = self.input.cur_chr;
        self.scan_four_bit_int()?;
        n = self.scanner.cur_val;
        if self.input.read_open[n as usize] as i32 != CLOSED {
            let mut t0 = take(&mut self.input.read_file[n as usize]);
            let r1 = a_close(&mut t0);
            self.input.read_file[n as usize] = t0;
            r1;
            self.input.read_open[n as usize] = CLOSED as u8;
        }
        if c != 0 {
            self.scan_optional_equals()?;
            self.scan_file_name()?;
            self.files
                .pack_file_name(
                    self.files.cur_name,
                    self.files.cur_area,
                    self.files.cur_ext,
                    &mut self.strings,
                );
            if self.find_input() {
                if {
                    let mut t2 = take(&mut self.input.read_file[n as usize]);
                    let r3 = self.files.a_open_in(&mut t2);
                    self.input.read_file[n as usize] = t2;
                    r3
                } {
                    self.input.read_open[n as usize] = JUST_OPEN as u8;
                }
            }
        }
        Ok(())
    }

    /// §1464
    pub fn issue_message(&mut self) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut c: i32 = 0;
        let mut s: StrNumber = StrNumber(0);
        c = self.input.cur_chr;
        let t0 = self.scan_toks(false, true)?;
        self.memory.set_link(Pointer(4999987), t0);
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.token_show(self.input.def_ref);
        self.printer.selector = old_setting;
        self.memory.flush_list(self.input.def_ref);
        if self.strings.pool_ptr + 1 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        s = self.strings.make_string()?;
        if c == 0 {
            if self.printer.term_offset + self.strings.length(s) > MAX_PRINT_LINE - 2 {
                self.printer.print_ln();
            } else if self.printer.term_offset > 0 || self.printer.file_offset > 0 {
                self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
            }
            self.printer.slow_print(s.0, &mut self.equivalents, &mut self.strings);
            self.printer.term_out.flush();
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(347, &mut self.equivalents, &mut self.strings);
            self.printer.slow_print(s.0, &mut self.equivalents, &mut self.strings);
            if self.equivalents.err_help() != 0 {
                self.errors.use_err_help = true;
            } else if self.errors.long_help_seen {
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = StrNumber(1651);
            } else {
                if self.errors.interaction < ERROR_STOP_MODE {
                    self.errors.long_help_seen = true;
                }
                self.errors.help_ptr = 4;
                self.errors.help_line[3] = StrNumber(1652);
                self.errors.help_line[2] = StrNumber(1653);
                self.errors.help_line[1] = StrNumber(1654);
                self.errors.help_line[0] = StrNumber(1655);
            };
            self.error()?;
            self.errors.use_err_help = false;
        };
        self.strings.str_ptr -= 1;
        self.strings.pool_ptr = self.strings.str_start[self.strings.str_ptr.index()];
        Ok(())
    }

    /// §1473
    pub fn shift_case(&mut self) -> Result<(), Exit> {
        let mut b: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut t: i32 = 0;
        let mut c: i32 = 0;
        b = Pointer(self.input.cur_chr);
        p = self.scan_toks(false, false)?;
        p = self.memory.link(self.input.def_ref);
        while p != 0 {
            t = self.memory.info(p);
            if t < 4352 {
                c = t % 256;
                if self.equivalents.equiv((b + c).0) != 0 {
                    self.memory.set_info(p, t - c + self.equivalents.equiv((b + c).0));
                }
            }
            p = self.memory.link(p);
        }
        self.begin_token_list(self.memory.link(self.input.def_ref), BACKED_UP)?;
        self.memory.set_link(self.input.def_ref, self.memory.avail);
        self.memory.avail = self.input.def_ref;
        self.memory.dyn_used -= 1;
        Ok(())
    }

    /// §1478
    pub fn show_whatever(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut t: i32 = 0;
        let mut m: i32 = 0;
        let mut l: i32 = 0;
        let mut n: i32 = 0;
        'l50: {
            match self.input.cur_chr {
                SHOW_LISTS_CODE => {
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.show_activities()?;
                }
                SHOW_BOX_CODE => {
                    self.scan_register_num()?;
                    if self.scanner.cur_val < 256 {
                        p = self.equivalents.box_(self.scanner.cur_val);
                    } else {
                        self.find_sa_element(
                            CurValLevel(4),
                            self.scanner.cur_val,
                            false,
                        )?;
                        if self.etex.cur_ptr == 0 {
                            p = Pointer(0);
                        } else {
                            p = self.memory.sa_ptr(self.etex.cur_ptr);
                        };
                    };
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.printer
                        .print_nl(
                            StrNumber(1671),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            self.scanner.cur_val,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_char(61, &mut self.equivalents, &mut self.strings);
                    if p == 0 {
                        self.printer
                            .print(425, &mut self.equivalents, &mut self.strings);
                    } else {
                        self.show_box(p)?;
                    };
                }
                SHOW_CODE => {
                    self.get_token()?;
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(1667),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    if self.input.cur_cs != 0 {
                        self.equivalents
                            .sprint_cs(
                                self.input.cur_cs,
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print_char(61, &mut self.equivalents, &mut self.strings);
                    }
                    self.print_meaning();
                    break 'l50;
                }
                SHOW_GROUPS => {
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.show_save_groups();
                }
                SHOW_IFS => {
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.printer
                        .print_nl(
                            StrNumber(347),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print_ln();
                    if self.conditionals.cond_ptr == 0 {
                        self.printer
                            .print_nl(
                                StrNumber(375),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1993, &mut self.equivalents, &mut self.strings);
                    } else {
                        p = self.conditionals.cond_ptr;
                        n = 0;
                        loop {
                            n += 1;
                            p = self.memory.link(p);
                            if p == 0 {
                                break;
                            }
                        };
                        p = self.conditionals.cond_ptr;
                        t = self.conditionals.cur_if;
                        l = self.conditionals.if_line;
                        m = self.conditionals.if_limit;
                        loop {
                            self.printer
                                .print_nl(
                                    StrNumber(1994),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print_int(n, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print(642, &mut self.equivalents, &mut self.strings);
                            self.print_cmd_chr(IF_TEST, t);
                            if m == FI_CODE {
                                self.printer
                                    .print_esc(
                                        StrNumber(921),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            if l != 0 {
                                self.printer
                                    .print(1992, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(l, &mut self.equivalents, &mut self.strings);
                            }
                            n -= 1;
                            t = self.memory.subtype(p);
                            l = self.memory.if_line_field(p);
                            m = self.memory.type_(p).0;
                            p = self.memory.link(p);
                            if p == 0 {
                                break;
                            }
                        };
                    };
                }
                _ => {
                    p = self.the_toks()?;
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(1667),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.token_show(Pointer(4999996));
                    self.memory.flush_list(self.memory.link(Pointer(4999996)));
                    break 'l50;
                }
            };
            self.equivalents.end_diagnostic(true, &mut self.printer, &mut self.strings);
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1672, &mut self.equivalents, &mut self.strings);
            if self.printer.selector == TERM_AND_LOG {
                if self.equivalents.tracing_online() <= 0 {
                    self.printer.selector = TERM_ONLY;
                    self.printer.print(1673, &mut self.equivalents, &mut self.strings);
                    self.printer.selector = TERM_AND_LOG;
                }
            }
        };
        if self.errors.interaction < ERROR_STOP_MODE {
            self.errors.help_ptr = 0;
            self.errors.error_count -= 1;
        } else if self.equivalents.tracing_online() > 0 {
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(1662);
            self.errors.help_line[1] = StrNumber(1663);
            self.errors.help_line[0] = StrNumber(1664);
        } else {
            self.errors.help_ptr = 5;
            self.errors.help_line[4] = StrNumber(1662);
            self.errors.help_line[3] = StrNumber(1663);
            self.errors.help_line[2] = StrNumber(1664);
            self.errors.help_line[1] = StrNumber(1665);
            self.errors.help_line[0] = StrNumber(1666);
        };
        self.error()?;
        Ok(())
    }

    /// The [`error`] routine calls on `give_err_help` if help is requested from
    /// the [`err_help`] parameter.
    ///
    /// §1469
    ///
    /// [`err_help`]: crate::equivalents::Equivalents::err_help
    /// [`error`]: crate::Tex::error
    pub fn give_err_help(&mut self) {
        self.token_show(Pointer(self.equivalents.err_help()));
    }
}
