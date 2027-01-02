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
//! Part 49 of the book, §1211 to §1301.
//!
//! ## §1211
//!
//! The long [`main_control`] procedure has now been fully specified, except for
//! certain activities that are independent of the current mode. These activities
//! do not change the current vlist or hlist or mlist; if they change anything,
//! it is the value of a parameter or the meaning of a control sequence.
//!
//! Assignments to values in [`eqtb`] can be global or local. Furthermore, a
//! control sequence can be defined to be ‘`\long`’ or ‘`\outer`’, and
//! it might or might not be expanded. The prefixes ‘`\global`’, ‘`\long`’,
//! and ‘`\outer`’ can occur in any order. Therefore we assign binary numeric
//! codes, making it possible to accumulate the union of all specified prefixes
//! by adding the corresponding codes.  (Pascal’s `set` operations could also
//! have been used.)
//!
//! ## §1213
//!
//! Every prefix, and every command code that might or might not be prefixed,
//! calls the action procedure [`prefixed_command`]. This routine accumulates
//! a sequence of prefixes until coming to a non-prefix, then it carries out
//! the command.
//!
//! ## §1217
//!
//! The previous routine does not have to adjust `a` so that `a mod 4=0`,
//! since the following routines test for the `\global` prefix as follows.
//!
//! ## §1220
//!
//! Here’s an example of the way many of the following routines operate.
//! (Unfortunately, they aren’t all as simple as this.)
//!
//! ## §1221
//!
//! When a [`def`] command has been scanned,
//! [`cur_chr`] is odd if the definition is supposed to be global, and
//! `cur_chr>=2` if the definition is supposed to be expanded.
//!
//! ## §1222
//!
//! Both `\let` and `\futurelet` share the command code [`let`].
//!
//! ## §1225
//!
//! A `\chardef` creates a control sequence whose `cmd` is [`char_given`];
//! a `\mathchardef` creates a control sequence whose `cmd` is [`math_given`];
//! and the corresponding `chr` is the character code or math code. A `\countdef`
//! or `\dimendef` or `\skipdef` or `\muskipdef` creates a control
//! sequence whose `cmd` is [`assign_int`] or … or [`assign_mu_glue`], and the
//! corresponding `chr` is the [`eqtb`] location of the internal register in question.
//!
//! ## §1227
//!
//! We temporarily define `p` to be [`relax`], so that an occurrence of `p`
//! while scanning the definition will simply stop the scanning instead of
//! producing an “undefined control sequence” error or expanding the
//! previous meaning.  This allows, for instance, ‘`\chardef\foo=123\foo`’.
//!
//! ## §1229
//!
//! The token-list parameters, `\output` and `\everypar`, etc., receive
//! their values in the following way. (For safety’s sake, we place an
//! enclosing pair of braces around an `\output` list.)
//!
//! ## §1231
//!
//! Similar routines are used to assign values to the numeric parameters.
//!
//! ## §1233
//!
//! The various character code tables are changed by the [`def_code`] commands,
//! and the font families are declared by [`def_family`].
//!
//! ## §1235
//!
//! The different types of code values have different legal ranges; the
//! following program is careful to check each case properly.
//!
//! ## §1238
//!
//! Next we consider changes to TeX’s numeric registers.
//!
//! ## §1240
//!
//! Here we use the fact that the consecutive codes `int_val..mu_val` and
//! `assign_int..assign_mu_glue` correspond to each other nicely.
//!
//! ## §1244
//!
//! The processing of boxes is somewhat different, because we may need
//! to scan and create an entire box before we actually change the value of the old
//! one.
//!
//! ## §1245
//!
//! The [`space_factor`] or [`prev_depth`] settings are changed when a [`set_aux`]
//! command is sensed. Similarly, [`prev_graf`] is changed in the presence of
//! [`set_prev_graf`], and [`dead_cycles`] or [`insert_penalties`] in the presence of
//! [`set_page_int`]. These definitions are always global.
//!
//! When some dimension of a box register is changed, the change isn’t exactly
//! global; but TeX does not look at the `\global` switch.
//!
//! ## §1251
//!
//! Paragraph shapes are set up in the obvious way.
//!
//! ## §1252
//!
//! Here’s something that isn’t quite so obvious. It guarantees that
//! [`info(par_shape_ptr)`] can hold any positive `n` for which [`get_node(2*n+1)`]
//! doesn’t overflow the memory capacity.
//!
//! ## §1253
//!
//! New hyphenation data is loaded by the [`hyph_data`] command.
//!
//! ## §1256
//!
//! All of TeX’s parameters are kept in [`eqtb`] except the font information,
//! the interaction mode, and the hyphenation tables; these are strictly global.
//!
//! ## §1259
//!
//! Here is where the information for a new font gets loaded.
//!
//! ## §1263
//!
//! When the user gives a new identifier to a font that was previously loaded,
//! the new name becomes the font identifier of record. Font names ‘`xyz`’ and
//! ‘`XYZ`’ are considered to be different.
//!
//! ## §1269
//!
//! The `\afterassignment` command puts a token into the global
//! variable [`after_token`]. This global variable is examined just after
//! every assignment has been performed.
//!
//! ## §1275
//!
//! Files for `\read` are opened and closed by the [`in_stream`] command.
//!
//! ## §1279
//!
//! The user can issue messages to the terminal, regardless of the
//! current mode.
//!
//! ## §1284
//!
//! If `\errmessage` occurs often in [`scroll_mode`], without user-defined
//! `\errhelp`, we don’t want to give a long help message each time. So we
//! give a verbose explanation only once.
//!
//! ## §1288
//!
//! The `\uppercase` and `\lowercase` commands are implemented by
//! building a token list and then changing the cases of the letters in it.
//!
//! ## §1292
//!
//! When the case of a `chr_code` changes, we don’t change the `cmd`.
//! We also change active characters, using the fact that
//! `cs_token_flag+active_base` is a multiple of 256.
//!
//! ## §1293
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
use crate::memory::tokens::SPACE_TOKEN;
use crate::commands::*;
use crate::modes::VMODE;
use crate::equivalents::*;
use crate::input::BACKED_UP;
use crate::input::files::a_close;
use crate::input::scan::{CurValLevel, DIMEN_VAL, GLUE_VAL, INT_VAL, MU_VAL, Scanner};
use crate::input::toks::{CLOSED, JUST_OPEN};
use crate::fonts::InternalFontNumber;
use pascal_rt::{odd, take};

/// [`shorthand_def`] for `\chardef`.
///
/// §1225
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const CHAR_DEF_CODE: i32 = 0;

/// [`shorthand_def`] for `\countdef`.
///
/// §1225
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const COUNT_DEF_CODE: i32 = 2;

/// [`shorthand_def`] for `\dimendef`.
///
/// §1225
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const DIMEN_DEF_CODE: i32 = 3;

/// [`shorthand_def`] for `\mathchardef`.
///
/// §1225
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const MATH_CHAR_DEF_CODE: i32 = 1;

/// [`shorthand_def`] for `\muskipdef`.
///
/// §1225
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const MU_SKIP_DEF_CODE: i32 = 5;

/// `\showbox`.
///
/// §1294
pub const SHOW_BOX_CODE: i32 = 1;

/// `\show`.
///
/// §1294
pub const SHOW_CODE: i32 = 0;

/// `\showlists`.
///
/// §1294
pub const SHOW_LISTS_CODE: i32 = 3;

/// `\showthe`.
///
/// §1294
pub const SHOW_THE_CODE: i32 = 2;

/// [`shorthand_def`] for `\skipdef`.
///
/// §1225
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const SKIP_DEF_CODE: i32 = 4;

/// [`shorthand_def`] for `\toksdef`.
///
/// §1225
///
/// [`shorthand_def`]: crate::commands::SHORTHAND_DEF
pub const TOKS_DEF_CODE: i32 = 6;

impl Scanner {
    /// When a glue register or parameter becomes zero, it will always point to
    /// `zero_glue` because of the following procedure. (Exception: The tabskip
    /// glue isn’t trapped while preambles are being scanned.)
    ///
    /// §1232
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
    /// §1218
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
                    .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
                self.printer.print(1186, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 5;
                self.errors.help_line[4] = StrNumber(1187);
                self.errors.help_line[3] = StrNumber(1188);
                self.errors.help_line[2] = StrNumber(1189);
                self.errors.help_line[1] = StrNumber(1190);
                self.errors.help_line[0] = StrNumber(1191);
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
    /// §1239
    pub fn do_register_command(&mut self, mut a: i32) -> Result<(), Exit> {
        let mut l: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut s: Pointer = Pointer(0);
        let mut p: CurValLevel = CurValLevel(0);
        'l40: {
            q = Pointer(self.input.cur_cmd.0);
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
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(684, &mut self.equivalents, &mut self.strings);
                    self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
                    self.printer.print(685, &mut self.equivalents, &mut self.strings);
                    self.print_cmd_chr(CurCmd(q.0), 0);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1212);
                    self.error()?;
                    return Ok(());
                }
            }
            p = CurValLevel(self.input.cur_chr);
            self.scan_eight_bit_int()?;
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
        if q.0 == REGISTER.0 {
            self.scan_optional_equals()?;
        } else if self.scan_keyword(StrNumber(1208))? {}
        self.arith.arith_error = false;
        if q < MULTIPLY {
            if p < GLUE_VAL {
                if p == INT_VAL {
                    self.scan_int()?;
                } else {
                    self.scan_dimen(false, false, false)?;
                };
                if q.0 == ADVANCE.0 {
                    self.scanner.cur_val
                        += self.equivalents.eqtb[(l.0 - 1) as usize].int();
                }
            } else {
                self.scan_glue(p)?;
                if q.0 == ADVANCE.0 {
                    q = self.new_spec(Pointer(self.scanner.cur_val))?;
                    r = Pointer(self.equivalents.equiv(l.0));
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
                                self.equivalents.eqtb[(l.0 - 1) as usize].int(),
                                Scaled(self.scanner.cur_val),
                                Scaled(0),
                                Scaled(2147483647),
                            )
                            .0;
                    } else {
                        self.scanner.cur_val = self
                            .arith
                            .mult_and_add(
                                self.equivalents.eqtb[(l.0 - 1) as usize].int(),
                                Scaled(self.scanner.cur_val),
                                Scaled(0),
                                Scaled(1073741823),
                            )
                            .0;
                    };
                } else {
                    self.scanner.cur_val = self
                        .arith
                        .x_over_n(
                            Scaled(self.equivalents.eqtb[(l.0 - 1) as usize].int()),
                            self.scanner.cur_val,
                        )
                        .0;
                };
            } else {
                s = Pointer(self.equivalents.equiv(l.0));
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
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(1209, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(1210);
            self.errors.help_line[0] = StrNumber(1211);
            if p >= GLUE_VAL {
                self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
            }
            self.error()?;
            return Ok(());
        }
        if p < GLUE_VAL {
            if a >= 4 {
                self.equivalents.geq_word_define(l, self.scanner.cur_val);
            } else {
                self.groups
                    .eq_word_define(l, self.scanner.cur_val, &mut self.equivalents)?;
            };
        } else {
            self.scanner.trap_zero_glue(&mut self.memory);
            if a >= 4 {
                self.equivalents
                    .geq_define(l, GLUE_REF, self.scanner.cur_val, &mut self.memory)?;
            } else {
                self.groups
                    .eq_define(
                        l,
                        GLUE_REF,
                        self.scanner.cur_val,
                        &mut self.equivalents,
                        &mut self.memory,
                    )?;
            };
        };
        Ok(())
    }

    /// §1246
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
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1215, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1216);
                    self.int_error(self.scanner.cur_val)?;
                } else {
                    self.modes.set_space_factor(self.scanner.cur_val);
                };
            };
        };
        Ok(())
    }

    /// §1247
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
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(957, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(531), &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = StrNumber(1217);
            self.int_error(self.scanner.cur_val)?;
        } else {
            self.modes.nest[p as usize].pg_field = self.scanner.cur_val;
            self.modes.cur_list = self.modes.nest[self.modes.nest_ptr as usize];
        };
        Ok(())
    }

    /// §1248
    pub fn alter_page_so_far(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        c = self.input.cur_chr;
        self.scan_optional_equals()?;
        self.scan_dimen(false, false, false)?;
        self.page.page_so_far[c as usize] = Scaled(self.scanner.cur_val);
        Ok(())
    }

    /// §1249
    pub fn alter_integer(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        c = self.input.cur_chr;
        self.scan_optional_equals()?;
        self.scan_int()?;
        if c == 0 {
            self.dvi.dead_cycles = self.scanner.cur_val;
        } else {
            self.page.insert_penalties = self.scanner.cur_val;
        };
        Ok(())
    }

    /// §1250
    pub fn alter_box_dimen(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        let mut b: i32 = 0;
        c = self.input.cur_chr;
        self.scan_eight_bit_int()?;
        b = self.scanner.cur_val;
        self.scan_optional_equals()?;
        self.scan_dimen(false, false, false)?;
        if self.equivalents.box_(b) != 0 {
            self.memory
                .mem[(self.equivalents.box_(b) + c).index()]
                .set_int(self.scanner.cur_val);
        }
        Ok(())
    }

    /// §1260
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
                t = self.equivalents.text(u.0);
            } else if u >= SINGLE_BASE {
                if u == NULL_CS {
                    t = StrNumber(1221);
                } else {
                    t = StrNumber((u - SINGLE_BASE).0);
                };
            } else {
                old_setting = self.printer.selector;
                self.printer.selector = NEW_STRING;
                self.printer.print(1221, &mut self.equivalents, &mut self.strings);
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
                            StrNumber(257),
                            POOL_SIZE - self.strings.init_pool_ptr.0,
                        ),
                    );
                }
                t = self.strings.make_string()?;
            };
            if a >= 4 {
                self.equivalents.geq_define(u, SET_FONT, FONT_BASE, &mut self.memory)?;
            } else {
                self.groups
                    .eq_define(
                        u,
                        SET_FONT,
                        FONT_BASE,
                        &mut self.equivalents,
                        &mut self.memory,
                    )?;
            };
            self.scan_optional_equals()?;
            self.scan_file_name()?;
            self.files.name_in_progress = true;
            if self.scan_keyword(StrNumber(1222))? {
                self.scan_dimen(false, false, false)?;
                s = Scaled(self.scanner.cur_val);
                if s <= 0 || s >= 134217728 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1224, &mut self.equivalents, &mut self.strings);
                    self.equivalents
                        .print_scaled(s, &mut self.printer, &mut self.strings);
                    self.printer.print(1225, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1226);
                    self.errors.help_line[0] = StrNumber(1227);
                    self.error()?;
                    s = Scaled(655360);
                }
            } else if self.scan_keyword(StrNumber(1223))? {
                self.scan_int()?;
                s = Scaled(-self.scanner.cur_val);
                if self.scanner.cur_val <= 0 || self.scanner.cur_val > 32768 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(551, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(552);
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
        self.equivalents.set_equiv(u.0, f.0);
        self.equivalents.eqtb[((FONT_ID_BASE + f).0 - 1) as usize] = self
            .equivalents
            .eqtb[(u.0 - 1) as usize];
        self.equivalents.set_font_id_text(f.0, t);
        Ok(())
    }

    /// §1268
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
    /// §1214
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
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1181, &mut self.equivalents, &mut self.strings);
                    self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
                    self.printer
                        .print_char(39, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1182);
                    self.back_error()?;
                    return Ok(());
                }
            }
            if self.input.cur_cmd != DEF && a % 4 != 0 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
                self.printer.print(684, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(1173),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(1183, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(1174),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(1184, &mut self.equivalents, &mut self.strings);
                self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
                self.printer.print_char(39, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = StrNumber(1185);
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
                        self.equivalents
                            .geq_define(
                                Pointer(CUR_FONT_LOC),
                                DATA,
                                self.input.cur_chr,
                                &mut self.memory,
                            )?;
                    } else {
                        self.groups
                            .eq_define(
                                Pointer(CUR_FONT_LOC),
                                DATA,
                                self.input.cur_chr,
                                &mut self.equivalents,
                                &mut self.memory,
                            )?;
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
                    if a >= 4 {
                        self.equivalents
                            .geq_define(
                                p,
                                CurCmd(CALL.0 + a % 4),
                                self.input.def_ref.0,
                                &mut self.memory,
                            )?;
                    } else {
                        self.groups
                            .eq_define(
                                p,
                                CurCmd(CALL.0 + a % 4),
                                self.input.def_ref.0,
                                &mut self.equivalents,
                                &mut self.memory,
                            )?;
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
                    }
                    if a >= 4 {
                        self.equivalents
                            .geq_define(
                                p,
                                self.input.cur_cmd,
                                self.input.cur_chr,
                                &mut self.memory,
                            )?;
                    } else {
                        self.groups
                            .eq_define(
                                p,
                                self.input.cur_cmd,
                                self.input.cur_chr,
                                &mut self.equivalents,
                                &mut self.memory,
                            )?;
                    };
                }
                SHORTHAND_DEF => {
                    n = self.input.cur_chr;
                    self.get_r_token()?;
                    p = self.input.cur_cs;
                    if a >= 4 {
                        self.equivalents.geq_define(p, RELAX, 256, &mut self.memory)?;
                    } else {
                        self.groups
                            .eq_define(
                                p,
                                RELAX,
                                256,
                                &mut self.equivalents,
                                &mut self.memory,
                            )?;
                    };
                    self.scan_optional_equals()?;
                    match n {
                        CHAR_DEF_CODE => {
                            self.scan_char_num()?;
                            if a >= 4 {
                                self.equivalents
                                    .geq_define(
                                        p,
                                        CHAR_GIVEN,
                                        self.scanner.cur_val,
                                        &mut self.memory,
                                    )?;
                            } else {
                                self.groups
                                    .eq_define(
                                        p,
                                        CHAR_GIVEN,
                                        self.scanner.cur_val,
                                        &mut self.equivalents,
                                        &mut self.memory,
                                    )?;
                            };
                        }
                        MATH_CHAR_DEF_CODE => {
                            self.scan_fifteen_bit_int()?;
                            if a >= 4 {
                                self.equivalents
                                    .geq_define(
                                        p,
                                        MATH_GIVEN,
                                        self.scanner.cur_val,
                                        &mut self.memory,
                                    )?;
                            } else {
                                self.groups
                                    .eq_define(
                                        p,
                                        MATH_GIVEN,
                                        self.scanner.cur_val,
                                        &mut self.equivalents,
                                        &mut self.memory,
                                    )?;
                            };
                        }
                        _ => {
                            self.scan_eight_bit_int()?;
                            match n {
                                COUNT_DEF_CODE => {
                                    if a >= 4 {
                                        self.equivalents
                                            .geq_define(
                                                p,
                                                ASSIGN_INT,
                                                COUNT_BASE + self.scanner.cur_val,
                                                &mut self.memory,
                                            )?;
                                    } else {
                                        self.groups
                                            .eq_define(
                                                p,
                                                ASSIGN_INT,
                                                COUNT_BASE + self.scanner.cur_val,
                                                &mut self.equivalents,
                                                &mut self.memory,
                                            )?;
                                    };
                                }
                                DIMEN_DEF_CODE => {
                                    if a >= 4 {
                                        self.equivalents
                                            .geq_define(
                                                p,
                                                ASSIGN_DIMEN,
                                                SCALED_BASE + self.scanner.cur_val,
                                                &mut self.memory,
                                            )?;
                                    } else {
                                        self.groups
                                            .eq_define(
                                                p,
                                                ASSIGN_DIMEN,
                                                SCALED_BASE + self.scanner.cur_val,
                                                &mut self.equivalents,
                                                &mut self.memory,
                                            )?;
                                    };
                                }
                                SKIP_DEF_CODE => {
                                    if a >= 4 {
                                        self.equivalents
                                            .geq_define(
                                                p,
                                                ASSIGN_GLUE,
                                                SKIP_BASE + self.scanner.cur_val,
                                                &mut self.memory,
                                            )?;
                                    } else {
                                        self.groups
                                            .eq_define(
                                                p,
                                                ASSIGN_GLUE,
                                                SKIP_BASE + self.scanner.cur_val,
                                                &mut self.equivalents,
                                                &mut self.memory,
                                            )?;
                                    };
                                }
                                MU_SKIP_DEF_CODE => {
                                    if a >= 4 {
                                        self.equivalents
                                            .geq_define(
                                                p,
                                                ASSIGN_MU_GLUE,
                                                MU_SKIP_BASE + self.scanner.cur_val,
                                                &mut self.memory,
                                            )?;
                                    } else {
                                        self.groups
                                            .eq_define(
                                                p,
                                                ASSIGN_MU_GLUE,
                                                MU_SKIP_BASE + self.scanner.cur_val,
                                                &mut self.equivalents,
                                                &mut self.memory,
                                            )?;
                                    };
                                }
                                TOKS_DEF_CODE => {
                                    if a >= 4 {
                                        self.equivalents
                                            .geq_define(
                                                p,
                                                ASSIGN_TOKS,
                                                TOKS_BASE + self.scanner.cur_val,
                                                &mut self.memory,
                                            )?;
                                    } else {
                                        self.groups
                                            .eq_define(
                                                p,
                                                ASSIGN_TOKS,
                                                TOKS_BASE + self.scanner.cur_val,
                                                &mut self.equivalents,
                                                &mut self.memory,
                                            )?;
                                    };
                                }
                                _ => {}
                            };
                        }
                    };
                }
                READ_TO_CS => {
                    self.scan_int()?;
                    n = self.scanner.cur_val;
                    if !self.scan_keyword(StrNumber(844))? {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(262),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1075, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(1202);
                        self.errors.help_line[0] = StrNumber(1203);
                        self.error()?;
                    }
                    self.get_r_token()?;
                    p = self.input.cur_cs;
                    self.read_toks(n, p)?;
                    if a >= 4 {
                        self.equivalents
                            .geq_define(
                                p,
                                CALL,
                                self.scanner.cur_val,
                                &mut self.memory,
                            )?;
                    } else {
                        self.groups
                            .eq_define(
                                p,
                                CALL,
                                self.scanner.cur_val,
                                &mut self.equivalents,
                                &mut self.memory,
                            )?;
                    };
                }
                TOKS_REGISTER | ASSIGN_TOKS => {
                    q = self.input.cur_cs;
                    if self.input.cur_cmd == TOKS_REGISTER {
                        self.scan_eight_bit_int()?;
                        p = Pointer(TOKS_BASE + self.scanner.cur_val);
                    } else {
                        p = Pointer(self.input.cur_chr);
                    };
                    self.scan_optional_equals()?;
                    loop {
                        self.get_x_token()?;
                        if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                            break;
                        }
                    };
                    if self.input.cur_cmd != LEFT_BRACE {
                        if self.input.cur_cmd == TOKS_REGISTER {
                            self.scan_eight_bit_int()?;
                            self.input.cur_cmd = ASSIGN_TOKS;
                            self.input.cur_chr = TOKS_BASE + self.scanner.cur_val;
                        }
                        if self.input.cur_cmd == ASSIGN_TOKS {
                            q = Pointer(self.equivalents.equiv(self.input.cur_chr));
                            if q == 0 {
                                if a >= 4 {
                                    self.equivalents
                                        .geq_define(p, UNDEFINED_CS, 0, &mut self.memory)?;
                                } else {
                                    self.groups
                                        .eq_define(
                                            p,
                                            UNDEFINED_CS,
                                            0,
                                            &mut self.equivalents,
                                            &mut self.memory,
                                        )?;
                                };
                            } else {
                                self.memory
                                    .set_token_ref_count(
                                        q.0,
                                        self.memory.token_ref_count(q.0) + 1,
                                    );
                                if a >= 4 {
                                    self.equivalents
                                        .geq_define(p, CALL, q.0, &mut self.memory)?;
                                } else {
                                    self.groups
                                        .eq_define(
                                            p,
                                            CALL,
                                            q.0,
                                            &mut self.equivalents,
                                            &mut self.memory,
                                        )?;
                                };
                            };
                            break 'l30;
                        }
                    }
                    self.back_input()?;
                    self.input.cur_cs = q;
                    q = self.scan_toks(false, false)?;
                    if self.memory.link(self.input.def_ref) == 0 {
                        if a >= 4 {
                            self.equivalents
                                .geq_define(p, UNDEFINED_CS, 0, &mut self.memory)?;
                        } else {
                            self.groups
                                .eq_define(
                                    p,
                                    UNDEFINED_CS,
                                    0,
                                    &mut self.equivalents,
                                    &mut self.memory,
                                )?;
                        };
                        self.memory.set_link(self.input.def_ref, self.memory.avail);
                        self.memory.avail = self.input.def_ref;
                        self.memory.dyn_used -= 1;
                    } else {
                        if p == OUTPUT_ROUTINE_LOC {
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
                        if a >= 4 {
                            self.equivalents
                                .geq_define(
                                    p,
                                    CALL,
                                    self.input.def_ref.0,
                                    &mut self.memory,
                                )?;
                        } else {
                            self.groups
                                .eq_define(
                                    p,
                                    CALL,
                                    self.input.def_ref.0,
                                    &mut self.equivalents,
                                    &mut self.memory,
                                )?;
                        };
                    };
                }
                ASSIGN_INT => {
                    p = Pointer(self.input.cur_chr);
                    self.scan_optional_equals()?;
                    self.scan_int()?;
                    if a >= 4 {
                        self.equivalents.geq_word_define(p, self.scanner.cur_val);
                    } else {
                        self.groups
                            .eq_word_define(
                                p,
                                self.scanner.cur_val,
                                &mut self.equivalents,
                            )?;
                    };
                }
                ASSIGN_DIMEN => {
                    p = Pointer(self.input.cur_chr);
                    self.scan_optional_equals()?;
                    self.scan_dimen(false, false, false)?;
                    if a >= 4 {
                        self.equivalents.geq_word_define(p, self.scanner.cur_val);
                    } else {
                        self.groups
                            .eq_word_define(
                                p,
                                self.scanner.cur_val,
                                &mut self.equivalents,
                            )?;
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
                        self.equivalents
                            .geq_define(
                                p,
                                GLUE_REF,
                                self.scanner.cur_val,
                                &mut self.memory,
                            )?;
                    } else {
                        self.groups
                            .eq_define(
                                p,
                                GLUE_REF,
                                self.scanner.cur_val,
                                &mut self.equivalents,
                                &mut self.memory,
                            )?;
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
                                StrNumber(262),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1204, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int(
                                self.scanner.cur_val,
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if p < DEL_CODE_BASE {
                            self.printer
                                .print(1205, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.printer
                                .print(1206, &mut self.equivalents, &mut self.strings);
                        };
                        self.printer
                            .print_int(n, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = StrNumber(1207);
                        self.error()?;
                        self.scanner.cur_val = 0;
                    }
                    if p < MATH_CODE_BASE {
                        if a >= 4 {
                            self.equivalents
                                .geq_define(
                                    p,
                                    DATA,
                                    self.scanner.cur_val,
                                    &mut self.memory,
                                )?;
                        } else {
                            self.groups
                                .eq_define(
                                    p,
                                    DATA,
                                    self.scanner.cur_val,
                                    &mut self.equivalents,
                                    &mut self.memory,
                                )?;
                        };
                    } else if p < DEL_CODE_BASE {
                        if a >= 4 {
                            self.equivalents
                                .geq_define(
                                    p,
                                    DATA,
                                    self.scanner.cur_val,
                                    &mut self.memory,
                                )?;
                        } else {
                            self.groups
                                .eq_define(
                                    p,
                                    DATA,
                                    self.scanner.cur_val,
                                    &mut self.equivalents,
                                    &mut self.memory,
                                )?;
                        };
                    } else if a >= 4 {
                        self.equivalents.geq_word_define(p, self.scanner.cur_val);
                    } else {
                        self.groups
                            .eq_word_define(
                                p,
                                self.scanner.cur_val,
                                &mut self.equivalents,
                            )?;
                    };
                }
                DEF_FAMILY => {
                    p = Pointer(self.input.cur_chr);
                    self.scan_four_bit_int()?;
                    p += self.scanner.cur_val;
                    self.scan_optional_equals()?;
                    self.scan_font_ident()?;
                    if a >= 4 {
                        self.equivalents
                            .geq_define(
                                p,
                                DATA,
                                self.scanner.cur_val,
                                &mut self.memory,
                            )?;
                    } else {
                        self.groups
                            .eq_define(
                                p,
                                DATA,
                                self.scanner.cur_val,
                                &mut self.equivalents,
                                &mut self.memory,
                            )?;
                    };
                }
                REGISTER | ADVANCE | CurCmd(MULTIPLY) | DIVIDE => {
                    self.do_register_command(a)?;
                }
                SET_BOX => {
                    self.scan_eight_bit_int()?;
                    if a >= 4 {
                        n = 256 + self.scanner.cur_val;
                    } else {
                        n = self.scanner.cur_val;
                    };
                    self.scan_optional_equals()?;
                    if self.errors.set_box_allowed {
                        self.scan_box(1073741824 + n)?;
                    } else {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(262),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(679, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_esc(
                                StrNumber(535),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(1213);
                        self.errors.help_line[0] = StrNumber(1214);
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
                    self.scan_optional_equals()?;
                    self.scan_int()?;
                    n = self.scanner.cur_val;
                    if n <= 0 {
                        p = Pointer(0);
                    } else {
                        p = self.get_node(2 * n + 1)?;
                        self.memory.set_info(p, n);
                        for i1 in 1..=n {
                            j = i1;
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
                        self.equivalents
                            .geq_define(
                                Pointer(PAR_SHAPE_LOC),
                                SHAPE_REF,
                                p.0,
                                &mut self.memory,
                            )?;
                    } else {
                        self.groups
                            .eq_define(
                                Pointer(PAR_SHAPE_LOC),
                                SHAPE_REF,
                                p.0,
                                &mut self.equivalents,
                                &mut self.memory,
                            )?;
                    };
                }
                HYPH_DATA => {
                    if self.input.cur_chr == 1 {
                        self.new_patterns()?;
                        break 'l30;
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(262),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1218, &mut self.equivalents, &mut self.strings);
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
                    self.scan_optional_equals()?;
                    self.scan_int()?;
                    if n == 0 {
                        self.fonts.hyphen_char[f.index()] = self.scanner.cur_val;
                    } else {
                        self.fonts.skew_char[f.index()] = self.scanner.cur_val;
                    };
                }
                DEF_FONT => {
                    self.new_font(a)?;
                }
                SET_INTERACTION => {
                    self.new_interaction();
                }
                _ => {
                    return Err(Exit::Confusion(StrNumber(1180)));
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
    /// §1273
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

    /// §1278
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

    /// §1282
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
                Exit::Overflow(StrNumber(257), POOL_SIZE - self.strings.init_pool_ptr.0),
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
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(337, &mut self.equivalents, &mut self.strings);
            self.printer.slow_print(s.0, &mut self.equivalents, &mut self.strings);
            if self.equivalents.err_help() != 0 {
                self.errors.use_err_help = true;
            } else if self.errors.long_help_seen {
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = StrNumber(1234);
            } else {
                if self.errors.interaction < ERROR_STOP_MODE {
                    self.errors.long_help_seen = true;
                }
                self.errors.help_ptr = 4;
                self.errors.help_line[3] = StrNumber(1235);
                self.errors.help_line[2] = StrNumber(1236);
                self.errors.help_line[1] = StrNumber(1237);
                self.errors.help_line[0] = StrNumber(1238);
            };
            self.error()?;
            self.errors.use_err_help = false;
        };
        self.strings.str_ptr -= 1;
        self.strings.pool_ptr = self.strings.str_start[self.strings.str_ptr.index()];
        Ok(())
    }

    /// §1291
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

    /// §1296
    pub fn show_whatever(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        'l50: {
            match self.input.cur_chr {
                SHOW_LISTS_CODE => {
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.show_activities();
                }
                SHOW_BOX_CODE => {
                    self.scan_eight_bit_int()?;
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.printer
                        .print_nl(
                            StrNumber(1256),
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
                    if self.equivalents.box_(self.scanner.cur_val) == 0 {
                        self.printer
                            .print(409, &mut self.equivalents, &mut self.strings);
                    } else {
                        self.show_box(self.equivalents.box_(self.scanner.cur_val));
                    };
                }
                SHOW_CODE => {
                    self.get_token()?;
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(1250),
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
                _ => {
                    p = self.the_toks()?;
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(1250),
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
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(1257, &mut self.equivalents, &mut self.strings);
            if self.printer.selector == TERM_AND_LOG {
                if self.equivalents.tracing_online() <= 0 {
                    self.printer.selector = TERM_ONLY;
                    self.printer.print(1258, &mut self.equivalents, &mut self.strings);
                    self.printer.selector = TERM_AND_LOG;
                }
            }
        };
        if self.errors.interaction < ERROR_STOP_MODE {
            self.errors.help_ptr = 0;
            self.errors.error_count -= 1;
        } else if self.equivalents.tracing_online() > 0 {
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(1245);
            self.errors.help_line[1] = StrNumber(1246);
            self.errors.help_line[0] = StrNumber(1247);
        } else {
            self.errors.help_ptr = 5;
            self.errors.help_line[4] = StrNumber(1245);
            self.errors.help_line[3] = StrNumber(1246);
            self.errors.help_line[2] = StrNumber(1247);
            self.errors.help_line[1] = StrNumber(1248);
            self.errors.help_line[0] = StrNumber(1249);
        };
        self.error()?;
        Ok(())
    }

    /// The [`error`] routine calls on `give_err_help` if help is requested from
    /// the [`err_help`] parameter.
    ///
    /// §1287
    ///
    /// [`err_help`]: crate::equivalents::Equivalents::err_help
    /// [`error`]: crate::Tex::error
    pub fn give_err_help(&mut self) {
        self.token_show(Pointer(self.equivalents.err_help()));
    }
}
