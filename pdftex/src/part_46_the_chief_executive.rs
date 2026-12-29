//! Part 46: The chief executive
//!
//! # §1213
//!
//! We come now to the `main_control` routine, which contains the master
//! switch that causes all the various pieces of TeX to do their things,
//! in the right order.
//!
//! In a sense, this is the grand climax of the program: It applies all the
//! tools that we have worked so hard to construct. In another sense, this is
//! the messiest part of the program: It necessarily refers to other pieces
//! of code all over the place, so that a person can’t fully understand what is
//! going on without paging back and forth to be reminded of conventions that
//! are defined elsewhere. We are now at the hub of the web, the central nervous
//! system that touches most of the other parts and ties them together.
//!
//! The structure of `main_control` itself is quite simple. There’s a label
//! called `big_switch`, at which point the next token of input is fetched
//! using `get_x_token`. Then the program branches at high speed into one of
//! about 100 possible directions, based on the value of the current
//! mode and the newly fetched command code; the sum `abs(mode)+cur_cmd`
//! indicates what to do next. For example, the case ‘`vmode+letter`’ arises
//! when a letter occurs in vertical mode (or internal vertical mode); this
//! case leads to instructions that initialize a new paragraph and enter
//! horizontal mode.
//!
//! The big `case` statement that contains this multiway switch has been labeled
//! `reswitch`, so that the program can `goto reswitch` when the next token
//! has already been fetched. Most of the cases are quite short; they call
//! an “action procedure” that does the work for that case, and then they
//! either `goto reswitch` or they “fall through” to the end of the `case`
//! statement, which returns control back to `big_switch`. Thus, `main_control`
//! is not an extremely large procedure, in spite of the multiplicity of things
//! it must do; it is small enough to be handled by Pascal compilers that put
//! severe restrictions on procedure size.
//!
//! One case is singled out for special treatment, because it accounts for most
//! of TeX’s activities in typical applications. The process of reading simple
//! text and converting it into `char_node` records, while looking for ligatures
//! and kerns, is part of TeX’s “inner loop”; the whole program runs
//! efficiently when its inner loop is fast, so this part has been written
//! with particular care.
//!
//! # §1215
//!
//! When a new token has just been fetched at `big_switch`, we have an
//! ideal place to monitor TeX’s activity.
//!
//! # §1216
//!
//! The following part of the program was first written in a structured
//! manner, according to the philosophy that “premature optimization is
//! the root of all evil.” Then it was rearranged into pieces of
//! spaghetti so that the most common actions could proceed with little or
//! no redundancy.
//!
//! The original unoptimized form of this algorithm resembles the
//! `reconstitute` procedure, which was described earlier in connection with
//! hyphenation. Again we have an implied “cursor” between characters
//! `cur_l` and `cur_r`. The main difference is that the `lig_stack` can now
//! contain a charnode as well as pseudo-ligatures; that stack is now
//! usually nonempty, because the next character of input (if any) has been
//! appended to it. In `main_control` we have
//!
//! ~~~text
//! |cur_r|=\cases{|character(lig_stack)|,&if |lig_stack>null|;\cr
//!   |font_bchar[cur_font]|,&otherwise;\cr}
//! ~~~
//!
//! except when `character(lig_stack)=font_false_bchar[cur_font]`.
//! Several additional global variables are needed.
//!
//! # §1217
//!
//! The boolean variables of the main loop are normally false, and always reset
//! to false before the loop is left. That saves us the extra work of initializing
//! each time.
//!
//! # §1218
//!
//! We leave the `space_factor` unchanged if `sf_code(cur_chr)=0`; otherwise we
//! set it equal to `sf_code(cur_chr)`, except that it should never change
//! from a value less than 1000 to a value exceeding 1000. The most common
//! case is `sf_code(cur_chr)=1000`, so we want that case to be fast.
//!
//! The overall structure of the main loop is presented here. Some program labels
//! are inside the individual sections.
//!
//! # §1219
//!
//! If `link(cur_q)` is nonnull when `wrapup` is invoked, `cur_q` points to
//! the list of characters that were consumed while building the ligature
//! character `cur_l`.
//!
//! A discretionary break is not inserted for an explicit hyphen when we are in
//! restricted horizontal mode. In particular, this avoids putting discretionary
//! nodes inside of other discretionaries.
//!
//! # §1221
//!
//! Here we are at `main_loop_move_lig`.
//! When we begin this code we have `cur_q=tail` and `cur_l=character(lig_stack)`.
//!
//! # §1222
//!
//! The result of `\char` can participate in a ligature or kern, so we must
//! look ahead for it.
//!
//! # §1223
//!
//! Even though comparatively few characters have a lig/kern program, several
//! of the instructions here count as part of TeX’s inner loop, since a
//! potentially long sequential search must be performed. For example, tests with
//! Computer Modern Roman showed that about 40 per cent of all characters
//! actually encountered in practice had a lig/kern program, and that about four
//! lig/kern commands were investigated for every such character.
//!
//! At the beginning of this code we have `main_i=char_info(main_f)(cur_l)`.
//!
//! # §1225
//!
//! When a ligature or kern instruction matches a character, we know from
//! `read_font_info` that the character exists in the font, even though we
//! haven’t verified its existence in the normal way.
//!
//! This section could be made into a subroutine, if the code inside
//! `main_control` needs to be shortened.
//!
//! ~~~text
//! \chardef\?='174 % vertical line to indicate character retention
//! ~~~
//!
//! # §1226
//!
//! The occurrence of blank spaces is almost part of TeX’s inner loop,
//! since we usually encounter about one space for every five non-blank characters.
//! Therefore `main_control` gives second-highest priority to ordinary spaces.
//!
//! When a glue parameter like `\spaceskip` is set to ‘`0pt`’, we will
//! see to it later that the corresponding glue specification is precisely
//! `zero_glue`, not merely a pointer to some specification that happens
//! to be full of zeroes. Therefore it is simple to test whether a glue parameter
//! is zero or not.
//!
//! # §1227
//!
//! Having `font_glue` allocated for each text font saves both time and memory.
//! If any of the three spacing parameters are subsequently changed by the
//! use of `\fontdimen`, the `find_font_dimen` procedure deallocates the
//! `font_glue` specification allocated here.
//!
//! # §1230
//!
//! Whew—that covers the main loop. We can now proceed at a leisurely
//! pace through the other combinations of possibilities.
//!
//! # §1231
//!
//! Here is a list of cases where the user has probably gotten into or out of math
//! mode by mistake. TeX will insert a dollar sign and rescan the current token.
//!
//! # §1233
//!
//! When erroneous situations arise, TeX usually issues an error message
//! specific to the particular error. For example, ‘`\noalign`’ should
//! not appear in any mode, since it is recognized by the `align_peek` routine
//! in all of its legitimate appearances; a special error message is given
//! when ‘`\noalign`’ occurs elsewhere. But sometimes the most appropriate
//! error message is simply that the user is not allowed to do what he or she
//! has attempted. For example, ‘`\moveleft`’ is allowed only in vertical mode,
//! and ‘`\lower`’ only in non-vertical modes.  Such cases are enumerated
//! here and in the other sections referred to under ‘See also ….’
//!
//! # §1237
//!
//! Either `\dump` or `\end` will cause `main_control` to enter the
//! endgame, since both of them have ‘`stop`’ as their command code.
use super::*;
impl Tex {
    /// Handle spaces when `space_factor<>1000`.
    ///
    /// §1228
    pub fn app_space(&mut self) {
        let mut q: i32 = 0;
        if self.space_factor() >= 2000 && self.xspace_skip() != MEM_BOT {
            q = self.new_param_glue(XSPACE_SKIP_CODE);
        } else {
            if self.space_skip() != MEM_BOT {
                self.main_p = self.space_skip();
            } else {
                self.main_p = self.font_glue[self.cur_font() as usize];
                if self.main_p == 0 {
                    self.main_p = self.new_spec(MEM_BOT);
                    self.main_k = self.param_base[self.cur_font() as usize]
                        + SPACE_CODE;
                    self.set_width(
                        self.main_p,
                        self.font_info[self.main_k as usize].int(),
                    );
                    self.set_stretch(
                        self.main_p,
                        self.font_info[(self.main_k + 1) as usize].int(),
                    );
                    self.set_shrink(
                        self.main_p,
                        self.font_info[(self.main_k + 2) as usize].int(),
                    );
                    self.font_glue[self.cur_font() as usize] = self.main_p;
                }
            };
            self.main_p = self.new_spec(self.main_p);
            if self.space_factor() >= 2000 {
                self.set_width(
                    self.main_p,
                    self.width(self.main_p)
                        + self
                            .font_info[(EXTRA_SPACE_CODE
                                + self.param_base[self.cur_font() as usize]) as usize]
                            .int(),
                );
            }
            let t0 = self
                .xn_over_d(self.stretch(self.main_p), self.space_factor(), 1000);
            self.set_stretch(self.main_p, t0);
            let t1 = self
                .xn_over_d(self.shrink(self.main_p), 1000, self.space_factor());
            self.set_shrink(self.main_p, t1);
            q = self.new_glue(self.main_p);
            self.set_glue_ref_count(self.main_p, 0);
        };
        self.set_link(self.tail(), q);
        self.set_tail(q);
    }
    /// §1232
    pub fn insert_dollar_sign(&mut self) {
        self.back_input();
        self.cur_tok = 804;
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(1421);
        self.help_ptr = 2;
        self.help_line[1] = 1422;
        self.help_line[0] = 1423;
        self.ins_error();
    }
    /// The ‘`you_cant`’ procedure prints a line saying that the current command
    /// is illegal in the current mode; it identifies these things symbolically.
    ///
    /// §1234
    pub fn you_cant(&mut self) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(775);
        self.print_cmd_chr(self.cur_cmd, self.cur_chr);
        self.print(1424);
        self.print_mode(self.mode());
    }
    /// §1235
    pub fn report_illegal_case(&mut self) {
        self.you_cant();
        self.help_ptr = 4;
        self.help_line[3] = 1425;
        self.help_line[2] = 1426;
        self.help_line[1] = 1427;
        self.help_line[0] = 1428;
        self.error();
    }
    /// Some operations are allowed only in privileged modes, i.e., in cases
    /// that `mode>0`. The `privileged` function is used to detect violations
    /// of this rule; it issues an error message and returns `false` if the
    /// current `mode` is negative.
    ///
    /// §1236
    pub fn privileged(&mut self) -> bool {
        let mut ret: bool = false;
        if self.mode() > 0 {
            ret = true;
        } else {
            self.report_illegal_case();
            ret = false;
        };
        ret
    }
    /// Do this when `\end` or `\dump` occurs.
    ///
    /// We don’t want to leave `main_control` immediately when a `stop` command
    /// is sensed, because it may be necessary to invoke an `\output` routine
    /// several times before things really grind to a halt. (The output routine
    /// might even say ‘`\gdef\end{...}`’, to prolong the life of the job.)
    /// Therefore `its_all_over` is `true` only when the current page
    /// and contribution list are empty, and when the last output was not a
    /// “dead cycle.”
    ///
    /// §1239
    pub fn its_all_over(&mut self) -> bool {
        let mut ret: bool = false;
        if self.privileged() {
            if 4999997 == self.page_tail && self.head() == self.tail()
                && self.dead_cycles == 0
            {
                ret = true;
                return ret;
            }
            self.back_input();
            self.prev_tail = self.tail();
            let t0 = self.new_null_box();
            self.set_link(self.tail(), t0);
            self.set_tail(self.link(self.tail()));
            self.set_width(self.tail(), self.hsize());
            self.prev_tail = self.tail();
            let t1 = self.new_glue(8);
            self.set_link(self.tail(), t1);
            self.set_tail(self.link(self.tail()));
            self.prev_tail = self.tail();
            let t2 = self.new_penalty(-1073741824);
            self.set_link(self.tail(), t2);
            self.set_tail(self.link(self.tail()));
            self.build_page();
        }
        ret = false;
        ret
    }
    /// Governs TeX’s activities.
    ///
    /// We shall concentrate first on the inner loop of `main_control`, deferring
    /// consideration of the other cases until later.
    ///
    /// §1214
    pub fn main_control(&mut self) {
        let mut t: i32 = 0;
        let mut tmp_k1: i32 = 0;
        let mut tmp_k2: i32 = 0;
        if self.every_job() != 0 {
            self.begin_token_list(self.every_job(), EVERY_JOB_TEXT);
        }
        'l60_loop: loop {
            'l120: {
                self.get_x_token();
                'l21_loop: loop {
                    'l70: {
                        if self.interrupt != 0 {
                            if self.ok_to_interrupt {
                                self.back_input();
                                if self.interrupt != 0 {
                                    self.pause_for_instructions();
                                }
                                continue 'l60_loop;
                            }
                        }
                        if self.tracing_commands() > 0 {
                            self.show_cur_cmd_chr();
                        }
                        match (self.mode()).abs() + self.cur_cmd {
                            115 | 116 | 172 => {
                                break 'l70;
                            }
                            120 => {
                                self.scan_char_num();
                                self.cur_chr = self.cur_val;
                                break 'l70;
                            }
                            169 => {
                                self.get_x_token();
                                if self.cur_cmd == LETTER || self.cur_cmd == OTHER_CHAR
                                    || self.cur_cmd == CHAR_GIVEN || self.cur_cmd == CHAR_NUM
                                {
                                    self.cancel_boundary = true;
                                }
                                continue 'l21_loop;
                            }
                            114 => {
                                if self.space_factor() == 1000
                                    || self.pdf_adjust_interword_glue() > 0
                                {
                                    break 'l120;
                                } else {
                                    self.app_space();
                                };
                            }
                            168 | 271 => {
                                break 'l120;
                            }
                            1 | 104 | 207 | 11 | 217 | 272 => {}
                            40 | 143 | 246 => {
                                if self.cur_chr == 0 {
                                    loop {
                                        self.get_x_token();
                                        if self.cur_cmd != SPACER {
                                            break;
                                        }
                                    };
                                    continue 'l21_loop;
                                } else {
                                    t = self.scanner_status;
                                    self.scanner_status = NORMAL;
                                    self.get_next();
                                    self.scanner_status = t;
                                    if self.cur_cs < HASH_BASE {
                                        self.cur_cs = self.prim_lookup(self.cur_cs - SINGLE_BASE);
                                    } else {
                                        self.cur_cs = self.prim_lookup(self.text(self.cur_cs));
                                    };
                                    if self.cur_cs != UNDEFINED_PRIMITIVE {
                                        self.cur_cmd = self.prim_eq_type(self.cur_cs);
                                        self.cur_chr = self.prim_equiv(self.cur_cs);
                                        self.cur_tok = 619620 + self.cur_cs;
                                        continue 'l21_loop;
                                    }
                                };
                            }
                            15 => {
                                if self.its_all_over() {
                                    return;
                                }
                            }
                            23 | 125 | 228 | 71 | 174 | 277 | 39 | 45 | 49 | 152 | 7
                            | 110 | 213 => {
                                self.report_illegal_case();
                            }
                            8 | 111 | 9 | 112 | 18 | 121 | 70 | 173 | 51 | 154 | 16
                            | 119 | 50 | 153 | 53 | 156 | 67 | 170 | 54 | 157 | 55 | 158
                            | 57 | 160 | 56 | 159 | 31 | 134 | 52 | 155 | 29 | 132 | 47
                            | 150 | 216 | 220 | 221 | 234 | 231 | 240 | 243 => {
                                self.insert_dollar_sign();
                            }
                            37 | 139 | 242 => {
                                self.prev_tail = self.tail();
                                let t7 = self.scan_rule_spec();
                                self.set_link(self.tail(), t7);
                                self.set_tail(self.link(self.tail()));
                                if (self.mode()).abs() == VMODE {
                                    self.set_prev_depth(self.pdf_ignored_dimen());
                                } else if (self.mode()).abs() == HMODE {
                                    self.set_space_factor(1000);
                                }
                            }
                            28 | 130 | 233 | 235 => {
                                self.append_glue();
                            }
                            30 | 133 | 236 | 237 => {
                                self.append_kern();
                            }
                            2 | 105 => {
                                self.new_save_level(SIMPLE_GROUP);
                            }
                            62 | 165 | 268 => {
                                self.new_save_level(SEMI_SIMPLE_GROUP);
                            }
                            63 | 166 | 269 => {
                                if self.cur_group == SEMI_SIMPLE_GROUP {
                                    self.unsave();
                                } else {
                                    self.off_save();
                                };
                            }
                            3 | 106 | 209 => {
                                self.handle_right_brace();
                            }
                            22 | 126 | 229 => {
                                t = self.cur_chr;
                                self.scan_dimen(false, false, false);
                                if t == 0 {
                                    self.scan_box(self.cur_val);
                                } else {
                                    self.scan_box(-self.cur_val);
                                };
                            }
                            32 | 135 | 238 => {
                                self.scan_box(1073807261 + self.cur_chr);
                            }
                            21 | 124 | 227 => {
                                self.begin_box(0);
                            }
                            44 => {
                                self.new_graf(self.cur_chr > 0);
                            }
                            12 | 13 | 17 | 69 | 4 | 24 | 36 | 46 | 48 | 27 | 34 | 65
                            | 66 => {
                                self.back_input();
                                self.new_graf(true);
                            }
                            147 | 250 => {
                                if self.cur_chr != 2 {
                                    self.indent_in_hmode();
                                }
                            }
                            14 => {
                                self.normal_paragraph();
                                if self.mode() > 0 {
                                    self.build_page();
                                }
                            }
                            117 => {
                                if self.align_state < 0 {
                                    self.off_save();
                                }
                                self.end_graf();
                                if self.mode() == VMODE {
                                    self.build_page();
                                }
                            }
                            118 | 131 | 140 | 128 | 136 => {
                                self.head_for_vmode();
                            }
                            38 | 141 | 244 | 142 | 245 => {
                                self.begin_insert_or_adjust();
                            }
                            19 | 122 | 225 => {
                                self.make_mark();
                            }
                            43 | 146 | 249 => {
                                self.append_penalty();
                            }
                            26 | 129 | 232 => {
                                self.delete_last();
                            }
                            25 | 127 | 230 => {
                                self.unpackage();
                            }
                            148 => {
                                self.append_italic_correction();
                            }
                            251 => {
                                self.prev_tail = self.tail();
                                let t8 = self.new_kern(0);
                                self.set_link(self.tail(), t8);
                                self.set_tail(self.link(self.tail()));
                            }
                            151 | 254 => {
                                self.append_discretionary();
                            }
                            149 => {
                                self.make_accent();
                            }
                            6 | 109 | 212 | 5 | 108 | 211 => {
                                self.align_error();
                            }
                            35 | 138 | 241 => {
                                self.no_align_error();
                            }
                            64 | 167 | 270 => {
                                self.omit_error();
                            }
                            33 => {
                                self.init_align();
                            }
                            137 => {
                                if self.cur_chr > 0 {
                                    if self
                                        .etex_enabled(self.texxet_en(), self.cur_cmd, self.cur_chr)
                                    {
                                        self.prev_tail = self.tail();
                                        let t9 = self.new_math(0, self.cur_chr);
                                        self.set_link(self.tail(), t9);
                                        self.set_tail(self.link(self.tail()));
                                    }
                                } else {
                                    self.init_align();
                                };
                            }
                            239 => {
                                if self.privileged() {
                                    if self.cur_group == MATH_SHIFT_GROUP {
                                        self.init_align();
                                    } else {
                                        self.off_save();
                                    };
                                }
                            }
                            10 | 113 => {
                                self.do_endv();
                            }
                            68 | 171 | 274 => {
                                self.cs_error();
                            }
                            107 => {
                                self.init_math();
                            }
                            255 => {
                                if self.privileged() {
                                    if self.cur_group == MATH_SHIFT_GROUP {
                                        self.start_eq_no();
                                    } else {
                                        self.off_save();
                                    };
                                }
                            }
                            208 => {
                                self.prev_tail = self.tail();
                                let t10 = self.new_noad();
                                self.set_link(self.tail(), t10);
                                self.set_tail(self.link(self.tail()));
                                self.back_input();
                                self.scan_math(self.tail() + 1);
                            }
                            218 | 219 | 275 => {
                                self.set_math_char(self.math_code(self.cur_chr));
                            }
                            223 => {
                                self.scan_char_num();
                                self.cur_chr = self.cur_val;
                                self.set_math_char(self.math_code(self.cur_chr));
                            }
                            224 => {
                                self.scan_fifteen_bit_int();
                                self.set_math_char(self.cur_val);
                            }
                            276 => {
                                self.set_math_char(self.cur_chr);
                            }
                            222 => {
                                self.scan_twenty_seven_bit_int();
                                self.set_math_char(self.cur_val / 4096);
                            }
                            257 => {
                                self.prev_tail = self.tail();
                                let t11 = self.new_noad();
                                self.set_link(self.tail(), t11);
                                self.set_tail(self.link(self.tail()));
                                self.set_type(self.tail(), self.cur_chr);
                                self.scan_math(self.tail() + 1);
                            }
                            258 => {
                                self.math_limit_switch();
                            }
                            273 => {
                                self.math_radical();
                            }
                            252 | 253 => {
                                self.math_ac();
                            }
                            263 => {
                                self.scan_spec(VCENTER_GROUP, false);
                                self.normal_paragraph();
                                self.push_nest();
                                self.set_mode(-1);
                                self.set_prev_depth(self.pdf_ignored_dimen());
                                if self.every_vbox() != 0 {
                                    self.begin_token_list(self.every_vbox(), EVERY_VBOX_TEXT);
                                }
                            }
                            260 => {
                                self.prev_tail = self.tail();
                                let t12 = self.new_style(self.cur_chr);
                                self.set_link(self.tail(), t12);
                                self.set_tail(self.link(self.tail()));
                            }
                            262 => {
                                self.prev_tail = self.tail();
                                let t13 = self.new_glue(MEM_BOT);
                                self.set_link(self.tail(), t13);
                                self.set_tail(self.link(self.tail()));
                                self.set_subtype(self.tail(), COND_MATH_GLUE);
                            }
                            261 => {
                                self.append_choices();
                            }
                            215 | 214 => {
                                self.sub_sup();
                            }
                            259 => {
                                self.math_fraction();
                            }
                            256 => {
                                self.math_left_right();
                            }
                            210 => {
                                if self.cur_group == MATH_SHIFT_GROUP {
                                    self.after_math();
                                } else {
                                    self.off_save();
                                };
                            }
                            72 | 175 | 278 | 73 | 176 | 279 | 74 | 177 | 280 | 75 | 178
                            | 281 | 76 | 179 | 282 | 77 | 180 | 283 | 78 | 181 | 284
                            | 79 | 182 | 285 | 80 | 183 | 286 | 81 | 184 | 287 | 82
                            | 185 | 288 | 83 | 186 | 289 | 84 | 187 | 290 | 85 | 188
                            | 291 | 86 | 189 | 292 | 87 | 190 | 293 | 88 | 191 | 294
                            | 89 | 192 | 295 | 102 | 205 | 308 | 103 | 206 | 309 | 90
                            | 193 | 296 | 91 | 194 | 297 | 92 | 195 | 298 | 93 | 196
                            | 299 | 94 | 197 | 300 | 95 | 198 | 301 | 96 | 199 | 302
                            | 97 | 200 | 303 | 98 | 201 | 304 | 99 | 202 | 305 | 100
                            | 203 | 306 | 101 | 204 | 307 => {
                                self.prefixed_command();
                            }
                            41 | 144 | 247 => {
                                self.get_token();
                                self.after_token = self.cur_tok;
                            }
                            42 | 145 | 248 => {
                                self.get_token();
                                self.save_for_after(self.cur_tok);
                            }
                            61 | 164 | 267 => {
                                self.open_or_close_in();
                            }
                            59 | 162 | 265 => {
                                self.issue_message();
                            }
                            58 | 161 | 264 => {
                                self.shift_case();
                            }
                            20 | 123 | 226 => {
                                self.show_whatever();
                            }
                            60 | 163 | 266 => {
                                self.do_extension();
                            }
                            _ => {}
                        };
                        continue 'l60_loop;
                    };
                    let mut machine0_at = 3;
                    'machine0: loop {
                        match machine0_at {
                            3 => {
                                self.main_s = self.sf_code(self.cur_chr);
                                if self.main_s == 1000 {
                                    self.set_space_factor(1000);
                                } else if self.main_s < 1000 {
                                    if self.main_s > 0 {
                                        self.set_space_factor(self.main_s);
                                    }
                                } else if self.space_factor() < 1000 {
                                    self.set_space_factor(1000);
                                } else {
                                    self.set_space_factor(self.main_s);
                                };
                                self.save_tail = 0;
                                self.main_f = self.cur_font();
                                self.bchar = self.font_bchar[self.main_f as usize] as i32;
                                self.false_bchar = self
                                    .font_false_bchar[self.main_f as usize] as i32;
                                if self.mode() > 0 {
                                    if self.language() != self.clang() {
                                        self.fix_language();
                                    }
                                }
                                self.lig_stack = self.avail;
                                if self.lig_stack == 0 {
                                    self.lig_stack = self.get_avail();
                                } else {
                                    self.avail = self.link(self.lig_stack);
                                    self.set_link(self.lig_stack, 0);
                                    self.dyn_used += 1;
                                };
                                self.set_type(self.lig_stack, self.main_f);
                                self.cur_l = self.cur_chr;
                                self.set_subtype(self.lig_stack, self.cur_l);
                                self.cur_q = self.tail();
                                tmp_k1 = self.get_auto_kern(self.main_f, 256, self.cur_l);
                                if tmp_k1 != 0 {
                                    if self.cur_l < 256 {
                                        if self.link(self.cur_q) > 0 {
                                            if self.subtype(self.tail())
                                                == self.hyphen_char[self.main_f as usize]
                                            {
                                                self.ins_disc = true;
                                            }
                                        }
                                        if self.ligature_present {
                                            self.main_p = self
                                                .new_ligature(
                                                    self.main_f,
                                                    self.cur_l,
                                                    self.link(self.cur_q),
                                                );
                                            if self.lft_hit {
                                                self.set_subtype(self.main_p, 2);
                                                self.lft_hit = false;
                                            }
                                            if self.rt_hit {
                                                if self.lig_stack == 0 {
                                                    self.set_subtype(
                                                        self.main_p,
                                                        self.subtype(self.main_p) + 1,
                                                    );
                                                    self.rt_hit = false;
                                                }
                                            }
                                            if self.pdf_prepend_kern() > 0 {
                                                tmp_k2 = self.get_auto_kern(self.main_f, 256, self.cur_l);
                                            } else {
                                                tmp_k2 = 0;
                                            };
                                            if tmp_k2 == 0 {
                                                self.set_link(self.cur_q, self.main_p);
                                                self.set_tail(self.main_p);
                                                self.ligature_present = false;
                                            } else {
                                                self.set_link(self.cur_q, tmp_k2);
                                                self.set_link(tmp_k2, self.main_p);
                                                self.set_tail(self.main_p);
                                                self.ligature_present = false;
                                            };
                                        }
                                        if self.ins_disc {
                                            self.ins_disc = false;
                                            if self.mode() > 0 {
                                                self.prev_tail = self.tail();
                                                let t1 = self.new_disc();
                                                self.set_link(self.tail(), t1);
                                                self.set_tail(self.link(self.tail()));
                                            }
                                        }
                                    }
                                    self.save_tail = self.tail();
                                    if !self.is_char_node(self.tail())
                                        && self.type_(self.tail()) == DISC_NODE
                                        && self.subtype(self.tail()) == 0
                                        && self.llink(self.tail()) == 0
                                        && self.rlink(self.tail()) == 0
                                        && self.link(self.prev_tail) == self.tail()
                                    {
                                        self.set_link(self.prev_tail, tmp_k1);
                                        self.set_link(tmp_k1, self.tail());
                                        self.prev_tail = tmp_k1;
                                    } else {
                                        self.prev_tail = self.tail();
                                        self.set_link(self.tail(), tmp_k1);
                                        self.set_tail(self.link(self.tail()));
                                    };
                                    machine0_at = 5;
                                    continue 'machine0;
                                }
                                if self.cancel_boundary {
                                    self.cancel_boundary = false;
                                    self.main_k = NON_ADDRESS;
                                } else {
                                    self.main_k = self.bchar_label[self.main_f as usize];
                                };
                                if self.main_k == NON_ADDRESS {
                                    machine0_at = 7;
                                    continue 'machine0;
                                }
                                self.cur_r = self.cur_l;
                                self.cur_l = 256;
                                machine0_at = 11;
                                continue 'machine0;
                            }
                            4 => {
                                if self.cur_l < 256 {
                                    if self.link(self.cur_q) > 0 {
                                        if self.subtype(self.tail())
                                            == self.hyphen_char[self.main_f as usize]
                                        {
                                            self.ins_disc = true;
                                        }
                                    }
                                    if self.ligature_present {
                                        self.main_p = self
                                            .new_ligature(
                                                self.main_f,
                                                self.cur_l,
                                                self.link(self.cur_q),
                                            );
                                        if self.lft_hit {
                                            self.set_subtype(self.main_p, 2);
                                            self.lft_hit = false;
                                        }
                                        if self.rt_hit {
                                            if self.lig_stack == 0 {
                                                self.set_subtype(
                                                    self.main_p,
                                                    self.subtype(self.main_p) + 1,
                                                );
                                                self.rt_hit = false;
                                            }
                                        }
                                        if self.pdf_prepend_kern() > 0 {
                                            tmp_k2 = self.get_auto_kern(self.main_f, 256, self.cur_l);
                                        } else {
                                            tmp_k2 = 0;
                                        };
                                        if tmp_k2 == 0 {
                                            self.set_link(self.cur_q, self.main_p);
                                            self.set_tail(self.main_p);
                                            self.ligature_present = false;
                                        } else {
                                            self.set_link(self.cur_q, tmp_k2);
                                            self.set_link(tmp_k2, self.main_p);
                                            self.set_tail(self.main_p);
                                            self.ligature_present = false;
                                        };
                                    }
                                    if self.ins_disc {
                                        self.ins_disc = false;
                                        if self.mode() > 0 {
                                            self.prev_tail = self.tail();
                                            let t2 = self.new_disc();
                                            self.set_link(self.tail(), t2);
                                            self.set_tail(self.link(self.tail()));
                                        }
                                    }
                                }
                                machine0_at = 5;
                            }
                            5 => {
                                if self.lig_stack == 0 {
                                    continue 'l21_loop;
                                }
                                self.cur_q = self.tail();
                                self.cur_l = self.subtype(self.lig_stack);
                                machine0_at = 6;
                            }
                            6 => {
                                if !self.is_char_node(self.lig_stack) {
                                    machine0_at = 13;
                                    continue 'machine0;
                                }
                                machine0_at = 7;
                            }
                            7 => {
                                if self.cur_chr < self.font_bc[self.main_f as usize] as i32
                                    || self.cur_chr > self.font_ec[self.main_f as usize] as i32
                                {
                                    self.char_warning(self.main_f, self.cur_chr);
                                    self.set_link(self.lig_stack, self.avail);
                                    self.avail = self.lig_stack;
                                    self.dyn_used -= 1;
                                    continue 'l60_loop;
                                }
                                self.main_i = self
                                    .font_info[(self.char_base[self.main_f as usize]
                                        + self.cur_l) as usize]
                                    .qqqq();
                                if !(self.main_i.b0() > MIN_QUARTERWORD) {
                                    self.char_warning(self.main_f, self.cur_chr);
                                    self.set_link(self.lig_stack, self.avail);
                                    self.avail = self.lig_stack;
                                    self.dyn_used -= 1;
                                    continue 'l60_loop;
                                }
                                self.set_link(self.tail(), self.lig_stack);
                                self.set_tail(self.lig_stack);
                                machine0_at = 8;
                            }
                            8 => {
                                self.get_next();
                                if self.cur_cmd == LETTER {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.cur_cmd == OTHER_CHAR {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.cur_cmd == CHAR_GIVEN {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                self.x_token();
                                if self.cur_cmd == LETTER {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.cur_cmd == OTHER_CHAR {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.cur_cmd == CHAR_GIVEN {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.cur_cmd == CHAR_NUM {
                                    self.scan_char_num();
                                    self.cur_chr = self.cur_val;
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.cur_cmd == NO_BOUNDARY {
                                    self.bchar = 256;
                                }
                                self.cur_r = self.bchar;
                                self.lig_stack = 0;
                                machine0_at = 10;
                                continue 'machine0;
                            }
                            9 => {
                                self.main_s = self.sf_code(self.cur_chr);
                                if self.main_s == 1000 {
                                    self.set_space_factor(1000);
                                } else if self.main_s < 1000 {
                                    if self.main_s > 0 {
                                        self.set_space_factor(self.main_s);
                                    }
                                } else if self.space_factor() < 1000 {
                                    self.set_space_factor(1000);
                                } else {
                                    self.set_space_factor(self.main_s);
                                };
                                self.lig_stack = self.avail;
                                if self.lig_stack == 0 {
                                    self.lig_stack = self.get_avail();
                                } else {
                                    self.avail = self.link(self.lig_stack);
                                    self.set_link(self.lig_stack, 0);
                                    self.dyn_used += 1;
                                };
                                self.set_type(self.lig_stack, self.main_f);
                                self.cur_r = self.cur_chr;
                                self.set_subtype(self.lig_stack, self.cur_r);
                                if self.cur_r == self.false_bchar {
                                    self.cur_r = 256;
                                }
                                machine0_at = 10;
                            }
                            10 => {
                                tmp_k1 = self
                                    .get_auto_kern(self.main_f, self.cur_l, self.cur_r);
                                if tmp_k1 != 0 {
                                    if self.cur_l < 256 {
                                        if self.link(self.cur_q) > 0 {
                                            if self.subtype(self.tail())
                                                == self.hyphen_char[self.main_f as usize]
                                            {
                                                self.ins_disc = true;
                                            }
                                        }
                                        if self.ligature_present {
                                            self.main_p = self
                                                .new_ligature(
                                                    self.main_f,
                                                    self.cur_l,
                                                    self.link(self.cur_q),
                                                );
                                            if self.lft_hit {
                                                self.set_subtype(self.main_p, 2);
                                                self.lft_hit = false;
                                            }
                                            if self.rt_hit {
                                                if self.lig_stack == 0 {
                                                    self.set_subtype(
                                                        self.main_p,
                                                        self.subtype(self.main_p) + 1,
                                                    );
                                                    self.rt_hit = false;
                                                }
                                            }
                                            if self.pdf_prepend_kern() > 0 {
                                                tmp_k2 = self.get_auto_kern(self.main_f, 256, self.cur_l);
                                            } else {
                                                tmp_k2 = 0;
                                            };
                                            if tmp_k2 == 0 {
                                                self.set_link(self.cur_q, self.main_p);
                                                self.set_tail(self.main_p);
                                                self.ligature_present = false;
                                            } else {
                                                self.set_link(self.cur_q, tmp_k2);
                                                self.set_link(tmp_k2, self.main_p);
                                                self.set_tail(self.main_p);
                                                self.ligature_present = false;
                                            };
                                        }
                                        if self.ins_disc {
                                            self.ins_disc = false;
                                            if self.mode() > 0 {
                                                self.prev_tail = self.tail();
                                                let t3 = self.new_disc();
                                                self.set_link(self.tail(), t3);
                                                self.set_tail(self.link(self.tail()));
                                            }
                                        }
                                    }
                                    self.save_tail = self.tail();
                                    if !self.is_char_node(self.tail())
                                        && self.type_(self.tail()) == DISC_NODE
                                        && self.subtype(self.tail()) == 0
                                        && self.llink(self.tail()) == 0
                                        && self.rlink(self.tail()) == 0
                                        && self.link(self.prev_tail) == self.tail()
                                    {
                                        self.set_link(self.prev_tail, tmp_k1);
                                        self.set_link(tmp_k1, self.tail());
                                        self.prev_tail = tmp_k1;
                                    } else {
                                        self.prev_tail = self.tail();
                                        self.set_link(self.tail(), tmp_k1);
                                        self.set_tail(self.link(self.tail()));
                                    };
                                    machine0_at = 5;
                                    continue 'machine0;
                                }
                                if self.main_i.b2() % 4 != LIG_TAG {
                                    machine0_at = 4;
                                    continue 'machine0;
                                }
                                if self.cur_r == 256 {
                                    machine0_at = 4;
                                    continue 'machine0;
                                }
                                self.main_k = self.lig_kern_base[self.main_f as usize]
                                    + self.main_i.b3();
                                self.main_j = self.font_info[self.main_k as usize].qqqq();
                                if self.main_j.b0() <= 128 {
                                    machine0_at = 12;
                                    continue 'machine0;
                                }
                                self.main_k = self.lig_kern_base[self.main_f as usize]
                                    + 256 * self.main_j.b2() + self.main_j.b3();
                                machine0_at = 11;
                            }
                            11 => {
                                self.main_j = self.font_info[self.main_k as usize].qqqq();
                                machine0_at = 12;
                            }
                            12 => {
                                if self.main_j.b1() == self.cur_r {
                                    if self.main_j.b0() <= 128 {
                                        if self.main_j.b2() >= 128 {
                                            if self.cur_l < 256 {
                                                if self.link(self.cur_q) > 0 {
                                                    if self.subtype(self.tail())
                                                        == self.hyphen_char[self.main_f as usize]
                                                    {
                                                        self.ins_disc = true;
                                                    }
                                                }
                                                if self.ligature_present {
                                                    self.main_p = self
                                                        .new_ligature(
                                                            self.main_f,
                                                            self.cur_l,
                                                            self.link(self.cur_q),
                                                        );
                                                    if self.lft_hit {
                                                        self.set_subtype(self.main_p, 2);
                                                        self.lft_hit = false;
                                                    }
                                                    if self.rt_hit {
                                                        if self.lig_stack == 0 {
                                                            self.set_subtype(
                                                                self.main_p,
                                                                self.subtype(self.main_p) + 1,
                                                            );
                                                            self.rt_hit = false;
                                                        }
                                                    }
                                                    if self.pdf_prepend_kern() > 0 {
                                                        tmp_k2 = self.get_auto_kern(self.main_f, 256, self.cur_l);
                                                    } else {
                                                        tmp_k2 = 0;
                                                    };
                                                    if tmp_k2 == 0 {
                                                        self.set_link(self.cur_q, self.main_p);
                                                        self.set_tail(self.main_p);
                                                        self.ligature_present = false;
                                                    } else {
                                                        self.set_link(self.cur_q, tmp_k2);
                                                        self.set_link(tmp_k2, self.main_p);
                                                        self.set_tail(self.main_p);
                                                        self.ligature_present = false;
                                                    };
                                                }
                                                if self.ins_disc {
                                                    self.ins_disc = false;
                                                    if self.mode() > 0 {
                                                        self.prev_tail = self.tail();
                                                        let t4 = self.new_disc();
                                                        self.set_link(self.tail(), t4);
                                                        self.set_tail(self.link(self.tail()));
                                                    }
                                                }
                                            }
                                            self.prev_tail = self.tail();
                                            let t5 = self
                                                .new_kern(
                                                    self
                                                        .font_info[(self.kern_base[self.main_f as usize]
                                                            + 256 * self.main_j.b2() + self.main_j.b3()) as usize]
                                                        .int(),
                                                );
                                            self.set_link(self.tail(), t5);
                                            self.set_tail(self.link(self.tail()));
                                            machine0_at = 5;
                                            continue 'machine0;
                                        }
                                        if self.cur_l == 256 {
                                            self.lft_hit = true;
                                        } else if self.lig_stack == 0 {
                                            self.rt_hit = true;
                                        }
                                        if self.interrupt != 0 {
                                            self.pause_for_instructions();
                                        }
                                        match self.main_j.b2() {
                                            1 | 5 => {
                                                self.cur_l = self.main_j.b3();
                                                self.main_i = self
                                                    .font_info[(self.char_base[self.main_f as usize]
                                                        + self.cur_l) as usize]
                                                    .qqqq();
                                                self.ligature_present = true;
                                            }
                                            2 | 6 => {
                                                self.cur_r = self.main_j.b3();
                                                if self.lig_stack == 0 {
                                                    self.lig_stack = self.new_lig_item(self.cur_r);
                                                    self.bchar = 256;
                                                } else if self.is_char_node(self.lig_stack) {
                                                    self.main_p = self.lig_stack;
                                                    self.lig_stack = self.new_lig_item(self.cur_r);
                                                    self.set_lig_ptr(self.lig_stack, self.main_p);
                                                } else {
                                                    self.set_subtype(self.lig_stack, self.cur_r);
                                                };
                                            }
                                            3 => {
                                                self.cur_r = self.main_j.b3();
                                                self.main_p = self.lig_stack;
                                                self.lig_stack = self.new_lig_item(self.cur_r);
                                                self.set_link(self.lig_stack, self.main_p);
                                            }
                                            7 | 11 => {
                                                if self.cur_l < 256 {
                                                    if self.link(self.cur_q) > 0 {
                                                        if self.subtype(self.tail())
                                                            == self.hyphen_char[self.main_f as usize]
                                                        {
                                                            self.ins_disc = true;
                                                        }
                                                    }
                                                    if self.ligature_present {
                                                        self.main_p = self
                                                            .new_ligature(
                                                                self.main_f,
                                                                self.cur_l,
                                                                self.link(self.cur_q),
                                                            );
                                                        if self.lft_hit {
                                                            self.set_subtype(self.main_p, 2);
                                                            self.lft_hit = false;
                                                        }
                                                        if false {
                                                            if self.lig_stack == 0 {
                                                                self.set_subtype(
                                                                    self.main_p,
                                                                    self.subtype(self.main_p) + 1,
                                                                );
                                                                self.rt_hit = false;
                                                            }
                                                        }
                                                        if self.pdf_prepend_kern() > 0 {
                                                            tmp_k2 = self.get_auto_kern(self.main_f, 256, self.cur_l);
                                                        } else {
                                                            tmp_k2 = 0;
                                                        };
                                                        if tmp_k2 == 0 {
                                                            self.set_link(self.cur_q, self.main_p);
                                                            self.set_tail(self.main_p);
                                                            self.ligature_present = false;
                                                        } else {
                                                            self.set_link(self.cur_q, tmp_k2);
                                                            self.set_link(tmp_k2, self.main_p);
                                                            self.set_tail(self.main_p);
                                                            self.ligature_present = false;
                                                        };
                                                    }
                                                    if self.ins_disc {
                                                        self.ins_disc = false;
                                                        if self.mode() > 0 {
                                                            self.prev_tail = self.tail();
                                                            let t6 = self.new_disc();
                                                            self.set_link(self.tail(), t6);
                                                            self.set_tail(self.link(self.tail()));
                                                        }
                                                    }
                                                }
                                                self.cur_q = self.tail();
                                                self.cur_l = self.main_j.b3();
                                                self.main_i = self
                                                    .font_info[(self.char_base[self.main_f as usize]
                                                        + self.cur_l) as usize]
                                                    .qqqq();
                                                self.ligature_present = true;
                                            }
                                            _ => {
                                                self.cur_l = self.main_j.b3();
                                                self.ligature_present = true;
                                                if self.lig_stack == 0 {
                                                    machine0_at = 4;
                                                    continue 'machine0;
                                                } else {
                                                    machine0_at = 6;
                                                    continue 'machine0;
                                                };
                                            }
                                        };
                                        if self.main_j.b2() > 4 {
                                            if self.main_j.b2() != 7 {
                                                machine0_at = 4;
                                                continue 'machine0;
                                            }
                                        }
                                        if self.cur_l < 256 {
                                            machine0_at = 10;
                                            continue 'machine0;
                                        }
                                        self.main_k = self.bchar_label[self.main_f as usize];
                                        machine0_at = 11;
                                        continue 'machine0;
                                    }
                                }
                                if self.main_j.b0() == 0 {
                                    self.main_k += 1;
                                } else {
                                    if self.main_j.b0() >= 128 {
                                        machine0_at = 4;
                                        continue 'machine0;
                                    }
                                    self.main_k = self.main_k + self.main_j.b0() + 1;
                                };
                                machine0_at = 11;
                                continue 'machine0;
                            }
                            _ => {
                                self.main_p = self.lig_ptr(self.lig_stack);
                                if self.main_p > 0 {
                                    self.prev_tail = self.tail();
                                    self.set_link(self.tail(), self.main_p);
                                    self.set_tail(self.link(self.tail()));
                                }
                                self.temp_ptr = self.lig_stack;
                                self.lig_stack = self.link(self.temp_ptr);
                                self.free_node(self.temp_ptr, SMALL_NODE_SIZE);
                                self.main_i = self
                                    .font_info[(self.char_base[self.main_f as usize]
                                        + self.cur_l) as usize]
                                    .qqqq();
                                self.ligature_present = true;
                                if self.lig_stack == 0 {
                                    if self.main_p > 0 {
                                        machine0_at = 8;
                                        continue 'machine0;
                                    } else {
                                        self.cur_r = self.bchar;
                                    };
                                } else {
                                    self.cur_r = self.subtype(self.lig_stack);
                                };
                                machine0_at = 10;
                                continue 'machine0;
                            }
                        };
                    };
                };
            };
            if self.space_skip() == MEM_BOT {
                self.main_p = self.font_glue[self.cur_font() as usize];
                if self.main_p == 0 {
                    self.main_p = self.new_spec(MEM_BOT);
                    self.main_k = self.param_base[self.cur_font() as usize]
                        + SPACE_CODE;
                    self.set_width(
                        self.main_p,
                        self.font_info[self.main_k as usize].int(),
                    );
                    self.set_stretch(
                        self.main_p,
                        self.font_info[(self.main_k + 1) as usize].int(),
                    );
                    self.set_shrink(
                        self.main_p,
                        self.font_info[(self.main_k + 2) as usize].int(),
                    );
                    self.font_glue[self.cur_font() as usize] = self.main_p;
                }
                self.temp_ptr = self.new_glue(self.main_p);
            } else {
                self.temp_ptr = self.new_param_glue(SPACE_SKIP_CODE);
            };
            if self.pdf_adjust_interword_glue() > 0 {
                self.adjust_interword_glue(self.tail(), self.temp_ptr);
            }
            self.set_link(self.tail(), self.temp_ptr);
            self.set_tail(self.temp_ptr);
            continue 'l60_loop;
        };
    }
}
