//! Part 49: Mode-independent processing
//!
//! # §1211
//!
//! The long `main_control` procedure has now been fully specified, except for
//! certain activities that are independent of the current mode. These activities
//! do not change the current vlist or hlist or mlist; if they change anything,
//! it is the value of a parameter or the meaning of a control sequence.
//!
//! Assignments to values in `eqtb` can be global or local. Furthermore, a
//! control sequence can be defined to be ‘`\long`’ or ‘`\outer`’, and
//! it might or might not be expanded. The prefixes ‘`\global`’, ‘`\long`’,
//! and ‘`\outer`’ can occur in any order. Therefore we assign binary numeric
//! codes, making it possible to accumulate the union of all specified prefixes
//! by adding the corresponding codes.  (Pascal’s `set` operations could also
//! have been used.)
//!
//! # §1213
//!
//! Every prefix, and every command code that might or might not be prefixed,
//! calls the action procedure `prefixed_command`. This routine accumulates
//! a sequence of prefixes until coming to a non-prefix, then it carries out
//! the command.
//!
//! # §1217
//!
//! The previous routine does not have to adjust `a` so that `a mod 4=0`,
//! since the following routines test for the `\global` prefix as follows.
//!
//! # §1220
//!
//! Here’s an example of the way many of the following routines operate.
//! (Unfortunately, they aren’t all as simple as this.)
//!
//! # §1221
//!
//! When a `def` command has been scanned,
//! `cur_chr` is odd if the definition is supposed to be global, and
//! `cur_chr>=2` if the definition is supposed to be expanded.
//!
//! # §1222
//!
//! Both `\let` and `\futurelet` share the command code `let`.
//!
//! # §1225
//!
//! A `\chardef` creates a control sequence whose `cmd` is `char_given`;
//! a `\mathchardef` creates a control sequence whose `cmd` is `math_given`;
//! and the corresponding `chr` is the character code or math code. A `\countdef`
//! or `\dimendef` or `\skipdef` or `\muskipdef` creates a control
//! sequence whose `cmd` is `assign_int` or … or `assign_mu_glue`, and the
//! corresponding `chr` is the `eqtb` location of the internal register in question.
//!
//! # §1227
//!
//! We temporarily define `p` to be `relax`, so that an occurrence of `p`
//! while scanning the definition will simply stop the scanning instead of
//! producing an “undefined control sequence” error or expanding the
//! previous meaning.  This allows, for instance, ‘`\chardef\foo=123\foo`’.
//!
//! # §1229
//!
//! The token-list parameters, `\output` and `\everypar`, etc., receive
//! their values in the following way. (For safety’s sake, we place an
//! enclosing pair of braces around an `\output` list.)
//!
//! # §1231
//!
//! Similar routines are used to assign values to the numeric parameters.
//!
//! # §1233
//!
//! The various character code tables are changed by the `def_code` commands,
//! and the font families are declared by `def_family`.
//!
//! # §1235
//!
//! The different types of code values have different legal ranges; the
//! following program is careful to check each case properly.
//!
//! # §1238
//!
//! Next we consider changes to TeX’s numeric registers.
//!
//! # §1240
//!
//! Here we use the fact that the consecutive codes `int_val..mu_val` and
//! `assign_int..assign_mu_glue` correspond to each other nicely.
//!
//! # §1244
//!
//! The processing of boxes is somewhat different, because we may need
//! to scan and create an entire box before we actually change the value of the old
//! one.
//!
//! # §1245
//!
//! The `space_factor` or `prev_depth` settings are changed when a `set_aux`
//! command is sensed. Similarly, `prev_graf` is changed in the presence of
//! `set_prev_graf`, and `dead_cycles` or `insert_penalties` in the presence of
//! `set_page_int`. These definitions are always global.
//!
//! When some dimension of a box register is changed, the change isn’t exactly
//! global; but TeX does not look at the `\global` switch.
//!
//! # §1251
//!
//! Paragraph shapes are set up in the obvious way.
//!
//! # §1252
//!
//! Here’s something that isn’t quite so obvious. It guarantees that
//! `info(par_shape_ptr)` can hold any positive `n` for which `get_node(2*n+1)`
//! doesn’t overflow the memory capacity.
//!
//! # §1253
//!
//! New hyphenation data is loaded by the `hyph_data` command.
//!
//! # §1256
//!
//! All of TeX’s parameters are kept in `eqtb` except the font information,
//! the interaction mode, and the hyphenation tables; these are strictly global.
//!
//! # §1259
//!
//! Here is where the information for a new font gets loaded.
//!
//! # §1263
//!
//! When the user gives a new identifier to a font that was previously loaded,
//! the new name becomes the font identifier of record. Font names ‘`xyz`’ and
//! ‘`XYZ`’ are considered to be different.
//!
//! # §1269
//!
//! The `\afterassignment` command puts a token into the global
//! variable `after_token`. This global variable is examined just after
//! every assignment has been performed.
//!
//! # §1275
//!
//! Files for `\read` are opened and closed by the `in_stream` command.
//!
//! # §1279
//!
//! The user can issue messages to the terminal, regardless of the
//! current mode.
//!
//! # §1284
//!
//! If `\errmessage` occurs often in `scroll_mode`, without user-defined
//! `\errhelp`, we don’t want to give a long help message each time. So we
//! give a verbose explanation only once.
//!
//! # §1288
//!
//! The `\uppercase` and `\lowercase` commands are implemented by
//! building a token list and then changing the cases of the letters in it.
//!
//! # §1292
//!
//! When the case of a `chr_code` changes, we don’t change the `cmd`.
//! We also change active characters, using the fact that
//! `cs_token_flag+active_base` is a multiple of 256.
//!
//! # §1293
//!
//! We come finally to the last pieces missing from `main_control`, namely the
//! ‘`\show`’ commands that are useful when debugging.
use super::*;
/// `shorthand_def` for `\chardef`.
///
/// §1225
pub const CHAR_DEF_CODE: i32 = 0;
/// `shorthand_def` for `\countdef`.
///
/// §1225
pub const COUNT_DEF_CODE: i32 = 2;
/// `shorthand_def` for `\dimendef`.
///
/// §1225
pub const DIMEN_DEF_CODE: i32 = 3;
/// `shorthand_def` for `\mathchardef`.
///
/// §1225
pub const MATH_CHAR_DEF_CODE: i32 = 1;
/// `shorthand_def` for `\muskipdef`.
///
/// §1225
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
/// `shorthand_def` for `\skipdef`.
///
/// §1225
pub const SKIP_DEF_CODE: i32 = 4;
/// `shorthand_def` for `\toksdef`.
///
/// §1225
pub const TOKS_DEF_CODE: i32 = 6;
impl Tex {
    /// When a control sequence is to be defined, by `\def` or `\let` or
    /// something similar, the `get_r_token` routine will substitute a special
    /// control sequence for a token that is not redefinable.
    ///
    /// §1218
    pub fn get_r_token(&mut self) {
        'l20_loop: loop {
            loop {
                self.get_token();
                if self.cur_tok != SPACE_TOKEN {
                    break;
                }
            };
            if self.cur_cs == 0 || self.cur_cs > FROZEN_CONTROL_SEQUENCE {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(262);
                self.print(1186);
                self.help_ptr = 5;
                self.help_line[4] = 1187;
                self.help_line[3] = 1188;
                self.help_line[2] = 1189;
                self.help_line[1] = 1190;
                self.help_line[0] = 1191;
                if self.cur_cs == 0 {
                    self.back_input();
                }
                self.cur_tok = 619609;
                self.ins_error();
                continue 'l20_loop;
            }
            break 'l20_loop;
        };
    }
    /// When a glue register or parameter becomes zero, it will always point to
    /// `zero_glue` because of the following procedure. (Exception: The tabskip
    /// glue isn’t trapped while preambles are being scanned.)
    ///
    /// §1232
    pub fn trap_zero_glue(&mut self) {
        if self.width(self.cur_val) == 0 && self.stretch(self.cur_val) == 0
            && self.shrink(self.cur_val) == 0
        {
            self.set_glue_ref_count(MEM_BOT, self.glue_ref_count(MEM_BOT) + 1);
            self.delete_glue_ref(self.cur_val);
            self.cur_val = MEM_BOT;
        }
    }
    /// We use the fact that `register<advance<multiply<divide`.
    ///
    /// §1239
    pub fn do_register_command(&mut self, mut a: i32) {
        let mut l: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut p: i32 = 0;
        'l40: {
            q = self.cur_cmd;
            if q != REGISTER {
                self.get_x_token();
                if self.cur_cmd >= ASSIGN_INT && self.cur_cmd <= ASSIGN_MU_GLUE {
                    l = self.cur_chr;
                    p = self.cur_cmd - ASSIGN_INT;
                    break 'l40;
                }
                if self.cur_cmd != REGISTER {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(684);
                    self.print_cmd_chr(self.cur_cmd, self.cur_chr);
                    self.print(685);
                    self.print_cmd_chr(q, 0);
                    self.help_ptr = 1;
                    self.help_line[0] = 1212;
                    self.error();
                    return;
                }
            }
            p = self.cur_chr;
            self.scan_eight_bit_int();
            match p {
                INT_VAL => {
                    l = self.cur_val + COUNT_BASE;
                }
                DIMEN_VAL => {
                    l = self.cur_val + SCALED_BASE;
                }
                GLUE_VAL => {
                    l = self.cur_val + SKIP_BASE;
                }
                MU_VAL => {
                    l = self.cur_val + MU_SKIP_BASE;
                }
                _ => {}
            };
        };
        if q == REGISTER {
            self.scan_optional_equals();
        } else if self.scan_keyword(1208) {}
        self.arith_error = false;
        if q < MULTIPLY {
            if p < GLUE_VAL {
                if p == INT_VAL {
                    self.scan_int();
                } else {
                    self.scan_dimen(false, false, false);
                };
                if q == ADVANCE {
                    self.cur_val += self.eqtb[(l - 1) as usize].int();
                }
            } else {
                self.scan_glue(p);
                if q == ADVANCE {
                    q = self.new_spec(self.cur_val);
                    r = self.equiv(l);
                    self.delete_glue_ref(self.cur_val);
                    self.set_width(q, self.width(q) + self.width(r));
                    if self.stretch(q) == 0 {
                        self.set_type(q, NORMAL);
                    }
                    if self.type_(q) == self.type_(r) {
                        self.set_stretch(q, self.stretch(q) + self.stretch(r));
                    } else if self.type_(q) < self.type_(r) && self.stretch(r) != 0 {
                        self.set_stretch(q, self.stretch(r));
                        self.set_type(q, self.type_(r));
                    }
                    if self.shrink(q) == 0 {
                        self.set_subtype(q, NORMAL);
                    }
                    if self.subtype(q) == self.subtype(r) {
                        self.set_shrink(q, self.shrink(q) + self.shrink(r));
                    } else if self.subtype(q) < self.subtype(r)
                        && self.shrink(r) != 0
                    {
                        self.set_shrink(q, self.shrink(r));
                        self.set_subtype(q, self.subtype(r));
                    }
                    self.cur_val = q;
                }
            };
        } else {
            self.scan_int();
            if p < GLUE_VAL {
                if q == MULTIPLY {
                    if p == INT_VAL {
                        self.cur_val = self
                            .mult_and_add(
                                self.eqtb[(l - 1) as usize].int(),
                                self.cur_val,
                                0,
                                2147483647,
                            );
                    } else {
                        self.cur_val = self
                            .mult_and_add(
                                self.eqtb[(l - 1) as usize].int(),
                                self.cur_val,
                                0,
                                1073741823,
                            );
                    };
                } else {
                    self.cur_val = self
                        .x_over_n(self.eqtb[(l - 1) as usize].int(), self.cur_val);
                };
            } else {
                s = self.equiv(l);
                r = self.new_spec(s);
                if q == MULTIPLY {
                    let t0 = self
                        .mult_and_add(self.width(s), self.cur_val, 0, 1073741823);
                    self.set_width(r, t0);
                    let t1 = self
                        .mult_and_add(self.stretch(s), self.cur_val, 0, 1073741823);
                    self.set_stretch(r, t1);
                    let t2 = self
                        .mult_and_add(self.shrink(s), self.cur_val, 0, 1073741823);
                    self.set_shrink(r, t2);
                } else {
                    let t3 = self.x_over_n(self.width(s), self.cur_val);
                    self.set_width(r, t3);
                    let t4 = self.x_over_n(self.stretch(s), self.cur_val);
                    self.set_stretch(r, t4);
                    let t5 = self.x_over_n(self.shrink(s), self.cur_val);
                    self.set_shrink(r, t5);
                };
                self.cur_val = r;
            };
        };
        if self.arith_error {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(1209);
            self.help_ptr = 2;
            self.help_line[1] = 1210;
            self.help_line[0] = 1211;
            if p >= GLUE_VAL {
                self.delete_glue_ref(self.cur_val);
            }
            self.error();
            return;
        }
        if p < GLUE_VAL {
            if a >= 4 {
                self.geq_word_define(l, self.cur_val);
            } else {
                self.eq_word_define(l, self.cur_val);
            };
        } else {
            self.trap_zero_glue();
            if a >= 4 {
                self.geq_define(l, GLUE_REF, self.cur_val);
            } else {
                self.eq_define(l, GLUE_REF, self.cur_val);
            };
        };
    }
    /// §1246
    pub fn alter_aux(&mut self) {
        let mut c: i32 = 0;
        if self.cur_chr != (self.mode()).abs() {
            self.report_illegal_case();
        } else {
            c = self.cur_chr;
            self.scan_optional_equals();
            if c == VMODE {
                self.scan_dimen(false, false, false);
                self.set_prev_depth(self.cur_val);
            } else {
                self.scan_int();
                if self.cur_val <= 0 || self.cur_val > 32767 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(1215);
                    self.help_ptr = 1;
                    self.help_line[0] = 1216;
                    self.int_error(self.cur_val);
                } else {
                    self.set_space_factor(self.cur_val);
                };
            };
        };
    }
    /// §1247
    pub fn alter_prev_graf(&mut self) {
        let mut p: i32 = 0;
        self.nest[self.nest_ptr as usize] = self.cur_list;
        p = self.nest_ptr;
        while (self.nest[p as usize].mode_field).abs() != VMODE {
            p -= 1;
        }
        self.scan_optional_equals();
        self.scan_int();
        if self.cur_val < 0 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(957);
            self.print_esc(531);
            self.help_ptr = 1;
            self.help_line[0] = 1217;
            self.int_error(self.cur_val);
        } else {
            self.nest[p as usize].pg_field = self.cur_val;
            self.cur_list = self.nest[self.nest_ptr as usize];
        };
    }
    /// §1248
    pub fn alter_page_so_far(&mut self) {
        let mut c: i32 = 0;
        c = self.cur_chr;
        self.scan_optional_equals();
        self.scan_dimen(false, false, false);
        self.page_so_far[c as usize] = self.cur_val;
    }
    /// §1249
    pub fn alter_integer(&mut self) {
        let mut c: i32 = 0;
        c = self.cur_chr;
        self.scan_optional_equals();
        self.scan_int();
        if c == 0 {
            self.dead_cycles = self.cur_val;
        } else {
            self.insert_penalties = self.cur_val;
        };
    }
    /// §1250
    pub fn alter_box_dimen(&mut self) {
        let mut c: i32 = 0;
        let mut b: i32 = 0;
        c = self.cur_chr;
        self.scan_eight_bit_int();
        b = self.cur_val;
        self.scan_optional_equals();
        self.scan_dimen(false, false, false);
        if self.box_(b) != 0 {
            self.mem[(self.box_(b) + c) as usize].set_int(self.cur_val);
        }
    }
    /// §1260
    pub fn new_font(&mut self, mut a: i32) {
        let mut u: i32 = 0;
        let mut s: i32 = 0;
        let mut f: i32 = 0;
        let mut t: i32 = 0;
        let mut old_setting: i32 = 0;
        let mut flushable_string: i32 = 0;
        'l50: {
            if self.job_name == 0 {
                self.open_log_file();
            }
            self.get_r_token();
            u = self.cur_cs;
            if u >= HASH_BASE {
                t = self.text(u);
            } else if u >= SINGLE_BASE {
                if u == NULL_CS {
                    t = 1221;
                } else {
                    t = u - SINGLE_BASE;
                };
            } else {
                old_setting = self.selector;
                self.selector = NEW_STRING;
                self.print(1221);
                self.print(u - ACTIVE_BASE);
                self.selector = old_setting;
                if self.pool_ptr + 1 > POOL_SIZE {
                    self.overflow(257, POOL_SIZE - self.init_pool_ptr);
                }
                t = self.make_string();
            };
            if a >= 4 {
                self.geq_define(u, SET_FONT, FONT_BASE);
            } else {
                self.eq_define(u, SET_FONT, FONT_BASE);
            };
            self.scan_optional_equals();
            self.scan_file_name();
            self.name_in_progress = true;
            if self.scan_keyword(1222) {
                self.scan_dimen(false, false, false);
                s = self.cur_val;
                if s <= 0 || s >= 134217728 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(1224);
                    self.print_scaled(s);
                    self.print(1225);
                    self.help_ptr = 2;
                    self.help_line[1] = 1226;
                    self.help_line[0] = 1227;
                    self.error();
                    s = 655360;
                }
            } else if self.scan_keyword(1223) {
                self.scan_int();
                s = -self.cur_val;
                if self.cur_val <= 0 || self.cur_val > 32768 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(551);
                    self.help_ptr = 1;
                    self.help_line[0] = 552;
                    self.int_error(self.cur_val);
                    s = -1000;
                }
            } else {
                s = -1000;
            };
            self.name_in_progress = false;
            flushable_string = self.str_ptr - 1;
            for i0 in 1..=self.font_ptr {
                f = i0;
                if self.str_eq_str(self.font_name[f as usize], self.cur_name)
                    && self.str_eq_str(self.font_area[f as usize], self.cur_area)
                {
                    if self.cur_name == flushable_string {
                        self.str_ptr -= 1;
                        self.pool_ptr = self.str_start[self.str_ptr as usize];
                        self.cur_name = self.font_name[f as usize];
                    }
                    if s > 0 {
                        if s == self.font_size[f as usize] {
                            break 'l50;
                        }
                    } else if self.font_size[f as usize]
                        == self.xn_over_d(self.font_dsize[f as usize], -s, 1000)
                    {
                        break 'l50;
                    }
                }
            }
            f = self.read_font_info(u, self.cur_name, self.cur_area, s);
        };
        self.set_equiv(u, f);
        self.eqtb[(FONT_ID_BASE + f - 1) as usize] = self.eqtb[(u - 1) as usize];
        self.set_font_id_text(f, t);
    }
    /// §1268
    pub fn new_interaction(&mut self) {
        self.print_ln();
        self.interaction = self.cur_chr;
        if self.interaction == BATCH_MODE {
            self.selector = NO_PRINT;
        } else {
            self.selector = TERM_ONLY;
        };
        if self.log_opened {
            self.selector += 2;
        }
    }
    /// If the user says, e.g., ‘`\global\global`’, the redundancy is
    /// silently accepted.
    ///
    /// §1214
    pub fn prefixed_command(&mut self) {
        let mut a: i32 = 0;
        let mut f: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut n: i32 = 0;
        let mut e: bool = false;
        'l30: {
            a = 0;
            while self.cur_cmd == PREFIX {
                if !odd(a / self.cur_chr) {
                    a += self.cur_chr;
                }
                loop {
                    self.get_x_token();
                    if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                        break;
                    }
                };
                if self.cur_cmd <= MAX_NON_PREFIXED_COMMAND {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(1181);
                    self.print_cmd_chr(self.cur_cmd, self.cur_chr);
                    self.print_char(39);
                    self.help_ptr = 1;
                    self.help_line[0] = 1182;
                    self.back_error();
                    return;
                }
            }
            if self.cur_cmd != DEF && a % 4 != 0 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(262);
                self.print(684);
                self.print_esc(1173);
                self.print(1183);
                self.print_esc(1174);
                self.print(1184);
                self.print_cmd_chr(self.cur_cmd, self.cur_chr);
                self.print_char(39);
                self.help_ptr = 1;
                self.help_line[0] = 1185;
                self.error();
            }
            if self.global_defs() != 0 {
                if self.global_defs() < 0 {
                    if a >= 4 {
                        a -= 4;
                    }
                } else if !(a >= 4) {
                    a += 4;
                }
            }
            match self.cur_cmd {
                SET_FONT => {
                    if a >= 4 {
                        self.geq_define(CUR_FONT_LOC, DATA, self.cur_chr);
                    } else {
                        self.eq_define(CUR_FONT_LOC, DATA, self.cur_chr);
                    };
                }
                DEF => {
                    if odd(self.cur_chr) && !(a >= 4) && self.global_defs() >= 0 {
                        a += 4;
                    }
                    e = self.cur_chr >= 2;
                    self.get_r_token();
                    p = self.cur_cs;
                    q = self.scan_toks(true, e);
                    if a >= 4 {
                        self.geq_define(p, CALL + a % 4, self.def_ref);
                    } else {
                        self.eq_define(p, CALL + a % 4, self.def_ref);
                    };
                }
                LET => {
                    n = self.cur_chr;
                    self.get_r_token();
                    p = self.cur_cs;
                    if n == NORMAL {
                        loop {
                            self.get_token();
                            if self.cur_cmd != SPACER {
                                break;
                            }
                        };
                        if self.cur_tok == 3133 {
                            self.get_token();
                            if self.cur_cmd == SPACER {
                                self.get_token();
                            }
                        }
                    } else {
                        self.get_token();
                        q = self.cur_tok;
                        self.get_token();
                        self.back_input();
                        self.cur_tok = q;
                        self.back_input();
                    };
                    if self.cur_cmd >= CALL {
                        self.set_token_ref_count(
                            self.cur_chr,
                            self.token_ref_count(self.cur_chr) + 1,
                        );
                    }
                    if a >= 4 {
                        self.geq_define(p, self.cur_cmd, self.cur_chr);
                    } else {
                        self.eq_define(p, self.cur_cmd, self.cur_chr);
                    };
                }
                SHORTHAND_DEF => {
                    n = self.cur_chr;
                    self.get_r_token();
                    p = self.cur_cs;
                    if a >= 4 {
                        self.geq_define(p, RELAX, 256);
                    } else {
                        self.eq_define(p, RELAX, 256);
                    };
                    self.scan_optional_equals();
                    match n {
                        CHAR_DEF_CODE => {
                            self.scan_char_num();
                            if a >= 4 {
                                self.geq_define(p, CHAR_GIVEN, self.cur_val);
                            } else {
                                self.eq_define(p, CHAR_GIVEN, self.cur_val);
                            };
                        }
                        MATH_CHAR_DEF_CODE => {
                            self.scan_fifteen_bit_int();
                            if a >= 4 {
                                self.geq_define(p, MATH_GIVEN, self.cur_val);
                            } else {
                                self.eq_define(p, MATH_GIVEN, self.cur_val);
                            };
                        }
                        _ => {
                            self.scan_eight_bit_int();
                            match n {
                                COUNT_DEF_CODE => {
                                    if a >= 4 {
                                        self.geq_define(p, ASSIGN_INT, COUNT_BASE + self.cur_val);
                                    } else {
                                        self.eq_define(p, ASSIGN_INT, COUNT_BASE + self.cur_val);
                                    };
                                }
                                DIMEN_DEF_CODE => {
                                    if a >= 4 {
                                        self.geq_define(
                                            p,
                                            ASSIGN_DIMEN,
                                            SCALED_BASE + self.cur_val,
                                        );
                                    } else {
                                        self.eq_define(p, ASSIGN_DIMEN, SCALED_BASE + self.cur_val);
                                    };
                                }
                                SKIP_DEF_CODE => {
                                    if a >= 4 {
                                        self.geq_define(p, ASSIGN_GLUE, SKIP_BASE + self.cur_val);
                                    } else {
                                        self.eq_define(p, ASSIGN_GLUE, SKIP_BASE + self.cur_val);
                                    };
                                }
                                MU_SKIP_DEF_CODE => {
                                    if a >= 4 {
                                        self.geq_define(
                                            p,
                                            ASSIGN_MU_GLUE,
                                            MU_SKIP_BASE + self.cur_val,
                                        );
                                    } else {
                                        self.eq_define(
                                            p,
                                            ASSIGN_MU_GLUE,
                                            MU_SKIP_BASE + self.cur_val,
                                        );
                                    };
                                }
                                TOKS_DEF_CODE => {
                                    if a >= 4 {
                                        self.geq_define(p, ASSIGN_TOKS, TOKS_BASE + self.cur_val);
                                    } else {
                                        self.eq_define(p, ASSIGN_TOKS, TOKS_BASE + self.cur_val);
                                    };
                                }
                                _ => {}
                            };
                        }
                    };
                }
                READ_TO_CS => {
                    self.scan_int();
                    n = self.cur_val;
                    if !self.scan_keyword(844) {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(262);
                        self.print(1075);
                        self.help_ptr = 2;
                        self.help_line[1] = 1202;
                        self.help_line[0] = 1203;
                        self.error();
                    }
                    self.get_r_token();
                    p = self.cur_cs;
                    self.read_toks(n, p);
                    if a >= 4 {
                        self.geq_define(p, CALL, self.cur_val);
                    } else {
                        self.eq_define(p, CALL, self.cur_val);
                    };
                }
                TOKS_REGISTER | ASSIGN_TOKS => {
                    q = self.cur_cs;
                    if self.cur_cmd == TOKS_REGISTER {
                        self.scan_eight_bit_int();
                        p = TOKS_BASE + self.cur_val;
                    } else {
                        p = self.cur_chr;
                    };
                    self.scan_optional_equals();
                    loop {
                        self.get_x_token();
                        if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                            break;
                        }
                    };
                    if self.cur_cmd != LEFT_BRACE {
                        if self.cur_cmd == TOKS_REGISTER {
                            self.scan_eight_bit_int();
                            self.cur_cmd = ASSIGN_TOKS;
                            self.cur_chr = TOKS_BASE + self.cur_val;
                        }
                        if self.cur_cmd == ASSIGN_TOKS {
                            q = self.equiv(self.cur_chr);
                            if q == 0 {
                                if a >= 4 {
                                    self.geq_define(p, UNDEFINED_CS, 0);
                                } else {
                                    self.eq_define(p, UNDEFINED_CS, 0);
                                };
                            } else {
                                self.set_token_ref_count(q, self.token_ref_count(q) + 1);
                                if a >= 4 {
                                    self.geq_define(p, CALL, q);
                                } else {
                                    self.eq_define(p, CALL, q);
                                };
                            };
                            break 'l30;
                        }
                    }
                    self.back_input();
                    self.cur_cs = q;
                    q = self.scan_toks(false, false);
                    if self.link(self.def_ref) == 0 {
                        if a >= 4 {
                            self.geq_define(p, UNDEFINED_CS, 0);
                        } else {
                            self.eq_define(p, UNDEFINED_CS, 0);
                        };
                        self.set_link(self.def_ref, self.avail);
                        self.avail = self.def_ref;
                        self.dyn_used -= 1;
                    } else {
                        if p == OUTPUT_ROUTINE_LOC {
                            let t0 = self.get_avail();
                            self.set_link(q, t0);
                            q = self.link(q);
                            self.set_info(q, 637);
                            q = self.get_avail();
                            self.set_info(q, 379);
                            self.set_link(q, self.link(self.def_ref));
                            self.set_link(self.def_ref, q);
                        }
                        if a >= 4 {
                            self.geq_define(p, CALL, self.def_ref);
                        } else {
                            self.eq_define(p, CALL, self.def_ref);
                        };
                    };
                }
                ASSIGN_INT => {
                    p = self.cur_chr;
                    self.scan_optional_equals();
                    self.scan_int();
                    if a >= 4 {
                        self.geq_word_define(p, self.cur_val);
                    } else {
                        self.eq_word_define(p, self.cur_val);
                    };
                }
                ASSIGN_DIMEN => {
                    p = self.cur_chr;
                    self.scan_optional_equals();
                    self.scan_dimen(false, false, false);
                    if a >= 4 {
                        self.geq_word_define(p, self.cur_val);
                    } else {
                        self.eq_word_define(p, self.cur_val);
                    };
                }
                ASSIGN_GLUE | ASSIGN_MU_GLUE => {
                    p = self.cur_chr;
                    n = self.cur_cmd;
                    self.scan_optional_equals();
                    if n == ASSIGN_MU_GLUE {
                        self.scan_glue(MU_VAL);
                    } else {
                        self.scan_glue(GLUE_VAL);
                    };
                    self.trap_zero_glue();
                    if a >= 4 {
                        self.geq_define(p, GLUE_REF, self.cur_val);
                    } else {
                        self.eq_define(p, GLUE_REF, self.cur_val);
                    };
                }
                DEF_CODE => {
                    if self.cur_chr == CAT_CODE_BASE {
                        n = MAX_CHAR_CODE;
                    } else if self.cur_chr == MATH_CODE_BASE {
                        n = 32768;
                    } else if self.cur_chr == SF_CODE_BASE {
                        n = 32767;
                    } else if self.cur_chr == DEL_CODE_BASE {
                        n = 16777215;
                    } else {
                        n = 255;
                    };
                    p = self.cur_chr;
                    self.scan_char_num();
                    p += self.cur_val;
                    self.scan_optional_equals();
                    self.scan_int();
                    if self.cur_val < 0 && p < DEL_CODE_BASE || self.cur_val > n {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(262);
                        self.print(1204);
                        self.print_int(self.cur_val);
                        if p < DEL_CODE_BASE {
                            self.print(1205);
                        } else {
                            self.print(1206);
                        };
                        self.print_int(n);
                        self.help_ptr = 1;
                        self.help_line[0] = 1207;
                        self.error();
                        self.cur_val = 0;
                    }
                    if p < MATH_CODE_BASE {
                        if a >= 4 {
                            self.geq_define(p, DATA, self.cur_val);
                        } else {
                            self.eq_define(p, DATA, self.cur_val);
                        };
                    } else if p < DEL_CODE_BASE {
                        if a >= 4 {
                            self.geq_define(p, DATA, self.cur_val);
                        } else {
                            self.eq_define(p, DATA, self.cur_val);
                        };
                    } else if a >= 4 {
                        self.geq_word_define(p, self.cur_val);
                    } else {
                        self.eq_word_define(p, self.cur_val);
                    };
                }
                DEF_FAMILY => {
                    p = self.cur_chr;
                    self.scan_four_bit_int();
                    p += self.cur_val;
                    self.scan_optional_equals();
                    self.scan_font_ident();
                    if a >= 4 {
                        self.geq_define(p, DATA, self.cur_val);
                    } else {
                        self.eq_define(p, DATA, self.cur_val);
                    };
                }
                REGISTER | ADVANCE | MULTIPLY | DIVIDE => {
                    self.do_register_command(a);
                }
                SET_BOX => {
                    self.scan_eight_bit_int();
                    if a >= 4 {
                        n = 256 + self.cur_val;
                    } else {
                        n = self.cur_val;
                    };
                    self.scan_optional_equals();
                    if self.set_box_allowed {
                        self.scan_box(1073741824 + n);
                    } else {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(262);
                        self.print(679);
                        self.print_esc(535);
                        self.help_ptr = 2;
                        self.help_line[1] = 1213;
                        self.help_line[0] = 1214;
                        self.error();
                    };
                }
                SET_AUX => {
                    self.alter_aux();
                }
                SET_PREV_GRAF => {
                    self.alter_prev_graf();
                }
                SET_PAGE_DIMEN => {
                    self.alter_page_so_far();
                }
                SET_PAGE_INT => {
                    self.alter_integer();
                }
                SET_BOX_DIMEN => {
                    self.alter_box_dimen();
                }
                SET_SHAPE => {
                    self.scan_optional_equals();
                    self.scan_int();
                    n = self.cur_val;
                    if n <= 0 {
                        p = 0;
                    } else {
                        p = self.get_node(2 * n + 1);
                        self.set_info(p, n);
                        for i1 in 1..=n {
                            j = i1;
                            self.scan_dimen(false, false, false);
                            self.mem[(p + 2 * j - 1) as usize].set_int(self.cur_val);
                            self.scan_dimen(false, false, false);
                            self.mem[(p + 2 * j) as usize].set_int(self.cur_val);
                        }
                    };
                    if a >= 4 {
                        self.geq_define(PAR_SHAPE_LOC, SHAPE_REF, p);
                    } else {
                        self.eq_define(PAR_SHAPE_LOC, SHAPE_REF, p);
                    };
                }
                HYPH_DATA => {
                    if self.cur_chr == 1 {
                        self.new_patterns();
                        break 'l30;
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(262);
                        self.print(1218);
                        self.help_ptr = 0;
                        self.error();
                        loop {
                            self.get_token();
                            if self.cur_cmd == RIGHT_BRACE {
                                break;
                            }
                        };
                        return;
                    } else {
                        self.new_hyph_exceptions();
                        break 'l30;
                    };
                }
                ASSIGN_FONT_DIMEN => {
                    self.find_font_dimen(true);
                    k = self.cur_val;
                    self.scan_optional_equals();
                    self.scan_dimen(false, false, false);
                    self.font_info[k as usize].set_int(self.cur_val);
                }
                ASSIGN_FONT_INT => {
                    n = self.cur_chr;
                    self.scan_font_ident();
                    f = self.cur_val;
                    self.scan_optional_equals();
                    self.scan_int();
                    if n == 0 {
                        self.hyphen_char[f as usize] = self.cur_val;
                    } else {
                        self.skew_char[f as usize] = self.cur_val;
                    };
                }
                DEF_FONT => {
                    self.new_font(a);
                }
                SET_INTERACTION => {
                    self.new_interaction();
                }
                _ => {
                    self.confusion(1180);
                }
            };
        };
        if self.after_token != 0 {
            self.cur_tok = self.after_token;
            self.back_input();
            self.after_token = 0;
        }
    }
    /// Here is a procedure that might be called ‘Get the next non-blank non-relax
    /// non-call non-assignment token’.
    ///
    /// §1273
    pub fn do_assignments(&mut self) {
        loop {
            loop {
                self.get_x_token();
                if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                    break;
                }
            };
            if self.cur_cmd <= MAX_NON_PREFIXED_COMMAND {
                return;
            }
            self.set_box_allowed = false;
            self.prefixed_command();
            self.set_box_allowed = true;
        };
    }
    /// §1278
    pub fn open_or_close_in(&mut self) {
        let mut c: i32 = 0;
        let mut n: i32 = 0;
        c = self.cur_chr;
        self.scan_four_bit_int();
        n = self.cur_val;
        if self.read_open[n as usize] as i32 != CLOSED {
            let mut t0 = take(&mut self.read_file[n as usize]);
            let r1 = self.a_close(&mut t0);
            self.read_file[n as usize] = t0;
            r1;
            self.read_open[n as usize] = CLOSED as u8;
        }
        if c != 0 {
            self.scan_optional_equals();
            self.scan_file_name();
            self.pack_file_name(self.cur_name, self.cur_area, self.cur_ext);
            if self.find_input() {
                if {
                    let mut t2 = take(&mut self.read_file[n as usize]);
                    let r3 = self.a_open_in(&mut t2);
                    self.read_file[n as usize] = t2;
                    r3
                } {
                    self.read_open[n as usize] = JUST_OPEN as u8;
                }
            }
        }
    }
    /// §1282
    pub fn issue_message(&mut self) {
        let mut old_setting: i32 = 0;
        let mut c: i32 = 0;
        let mut s: i32 = 0;
        c = self.cur_chr;
        let t0 = self.scan_toks(false, true);
        self.set_link(4999987, t0);
        old_setting = self.selector;
        self.selector = NEW_STRING;
        self.token_show(self.def_ref);
        self.selector = old_setting;
        self.flush_list(self.def_ref);
        if self.pool_ptr + 1 > POOL_SIZE {
            self.overflow(257, POOL_SIZE - self.init_pool_ptr);
        }
        s = self.make_string();
        if c == 0 {
            if self.term_offset + self.length(s) > MAX_PRINT_LINE - 2 {
                self.print_ln();
            } else if self.term_offset > 0 || self.file_offset > 0 {
                self.print_char(32);
            }
            self.slow_print(s);
            self.term_out.flush();
        } else {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(337);
            self.slow_print(s);
            if self.err_help() != 0 {
                self.use_err_help = true;
            } else if self.long_help_seen {
                self.help_ptr = 1;
                self.help_line[0] = 1234;
            } else {
                if self.interaction < ERROR_STOP_MODE {
                    self.long_help_seen = true;
                }
                self.help_ptr = 4;
                self.help_line[3] = 1235;
                self.help_line[2] = 1236;
                self.help_line[1] = 1237;
                self.help_line[0] = 1238;
            };
            self.error();
            self.use_err_help = false;
        };
        self.str_ptr -= 1;
        self.pool_ptr = self.str_start[self.str_ptr as usize];
    }
    /// §1291
    pub fn shift_case(&mut self) {
        let mut b: i32 = 0;
        let mut p: i32 = 0;
        let mut t: i32 = 0;
        let mut c: i32 = 0;
        b = self.cur_chr;
        p = self.scan_toks(false, false);
        p = self.link(self.def_ref);
        while p != 0 {
            t = self.info(p);
            if t < 4352 {
                c = t % 256;
                if self.equiv(b + c) != 0 {
                    self.set_info(p, t - c + self.equiv(b + c));
                }
            }
            p = self.link(p);
        }
        self.begin_token_list(self.link(self.def_ref), BACKED_UP);
        self.set_link(self.def_ref, self.avail);
        self.avail = self.def_ref;
        self.dyn_used -= 1;
    }
    /// §1296
    pub fn show_whatever(&mut self) {
        let mut p: i32 = 0;
        'l50: {
            match self.cur_chr {
                SHOW_LISTS_CODE => {
                    self.begin_diagnostic();
                    self.show_activities();
                }
                SHOW_BOX_CODE => {
                    self.scan_eight_bit_int();
                    self.begin_diagnostic();
                    self.print_nl(1256);
                    self.print_int(self.cur_val);
                    self.print_char(61);
                    if self.box_(self.cur_val) == 0 {
                        self.print(409);
                    } else {
                        self.show_box(self.box_(self.cur_val));
                    };
                }
                SHOW_CODE => {
                    self.get_token();
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(1250);
                    if self.cur_cs != 0 {
                        self.sprint_cs(self.cur_cs);
                        self.print_char(61);
                    }
                    self.print_meaning();
                    break 'l50;
                }
                _ => {
                    p = self.the_toks();
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(1250);
                    self.token_show(4999996);
                    self.flush_list(self.link(4999996));
                    break 'l50;
                }
            };
            self.end_diagnostic(true);
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(1257);
            if self.selector == TERM_AND_LOG {
                if self.tracing_online() <= 0 {
                    self.selector = TERM_ONLY;
                    self.print(1258);
                    self.selector = TERM_AND_LOG;
                }
            }
        };
        if self.interaction < ERROR_STOP_MODE {
            self.help_ptr = 0;
            self.error_count -= 1;
        } else if self.tracing_online() > 0 {
            self.help_ptr = 3;
            self.help_line[2] = 1245;
            self.help_line[1] = 1246;
            self.help_line[0] = 1247;
        } else {
            self.help_ptr = 5;
            self.help_line[4] = 1245;
            self.help_line[3] = 1246;
            self.help_line[2] = 1247;
            self.help_line[1] = 1248;
            self.help_line[0] = 1249;
        };
        self.error();
    }
    /// The `error` routine calls on `give_err_help` if help is requested from
    /// the `err_help` parameter.
    ///
    /// §1287
    pub fn give_err_help(&mut self) {
        self.token_show(self.err_help());
    }
}
