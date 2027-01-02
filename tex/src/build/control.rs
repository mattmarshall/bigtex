//! The chief executive: what each command does in each mode.
//!
//! Methods of [`Tex`]:
//!
//! - [`app_space`](crate::Tex::app_space): Handle spaces when `space_factor<>1000`.
//! - [`insert_dollar_sign`](crate::Tex::insert_dollar_sign)
//! - [`you_cant`](crate::Tex::you_cant): The ‘`you_cant`’ procedure prints a line saying that the current command is illegal in the current mode; it identifies these things symbolically.
//! - [`report_illegal_case`](crate::Tex::report_illegal_case)
//! - [`privileged`](crate::Tex::privileged): Some operations are allowed only in privileged modes, i.e., in cases that `mode>0`.
//! - [`its_all_over`](crate::Tex::its_all_over): Do this when `\end` or `\dump` occurs.
//! - [`main_control`](crate::Tex::main_control): Governs TeX’s activities.
//!
//! # The chief executive
//!
//! Part 46 of the book, §1032 to §1057.
//!
//! ## §1032
//!
//! We come now to the [`main_control`] routine, which contains the master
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
//! The structure of [`main_control`] itself is quite simple. There’s a label
//! called `big_switch`, at which point the next token of input is fetched
//! using [`get_x_token`]. Then the program branches at high speed into one of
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
//! statement, which returns control back to `big_switch`. Thus, [`main_control`]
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
//! ## §1034
//!
//! When a new token has just been fetched at `big_switch`, we have an
//! ideal place to monitor TeX’s activity.
//!
//! ## §1035
//!
//! The following part of the program was first written in a structured
//! manner, according to the philosophy that “premature optimization is
//! the root of all evil.” Then it was rearranged into pieces of
//! spaghetti so that the most common actions could proceed with little or
//! no redundancy.
//!
//! The original unoptimized form of this algorithm resembles the
//! [`reconstitute`] procedure, which was described earlier in connection with
//! hyphenation. Again we have an implied “cursor” between characters
//! [`cur_l`] and [`cur_r`]. The main difference is that the [`lig_stack`] can now
//! contain a charnode as well as pseudo-ligatures; that stack is now
//! usually nonempty, because the next character of input (if any) has been
//! appended to it. In [`main_control`] we have
//!
//! ~~~text
//! |cur_r|=\cases{|character(lig_stack)|,&if |lig_stack>null|;\cr
//!   |font_bchar[cur_font]|,&otherwise;\cr}
//! ~~~
//!
//! except when `character(lig_stack)=font_false_bchar[cur_font]`.
//! Several additional global variables are needed.
//!
//! ## §1036
//!
//! The boolean variables of the main loop are normally false, and always reset
//! to false before the loop is left. That saves us the extra work of initializing
//! each time.
//!
//! ## §1037
//!
//! We leave the [`space_factor`] unchanged if `sf_code(cur_chr)=0`; otherwise we
//! set it equal to [`sf_code(cur_chr)`], except that it should never change
//! from a value less than 1000 to a value exceeding 1000. The most common
//! case is `sf_code(cur_chr)=1000`, so we want that case to be fast.
//!
//! The overall structure of the main loop is presented here. Some program labels
//! are inside the individual sections.
//!
//! ## §1038
//!
//! If [`link(cur_q)`] is nonnull when `wrapup` is invoked, [`cur_q`] points to
//! the list of characters that were consumed while building the ligature
//! character [`cur_l`].
//!
//! A discretionary break is not inserted for an explicit hyphen when we are in
//! restricted horizontal mode. In particular, this avoids putting discretionary
//! nodes inside of other discretionaries.
//!
//! ## §1040
//!
//! Here we are at `main_loop_move_lig`.
//! When we begin this code we have `cur_q=tail` and `cur_l=character(lig_stack)`.
//!
//! ## §1041
//!
//! The result of `\char` can participate in a ligature or kern, so we must
//! look ahead for it.
//!
//! ## §1042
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
//! ## §1043
//!
//! When a ligature or kern instruction matches a character, we know from
//! [`read_font_info`] that the character exists in the font, even though we
//! haven’t verified its existence in the normal way.
//!
//! This section could be made into a subroutine, if the code inside
//! [`main_control`] needs to be shortened.
//!
//! ~~~text
//! \chardef\?='174 % vertical line to indicate character retention
//! ~~~
//!
//! ## §1044
//!
//! The occurrence of blank spaces is almost part of TeX’s inner loop,
//! since we usually encounter about one space for every five non-blank characters.
//! Therefore [`main_control`] gives second-highest priority to ordinary spaces.
//!
//! When a glue parameter like `\spaceskip` is set to ‘`0pt`’, we will
//! see to it later that the corresponding glue specification is precisely
//! `zero_glue`, not merely a pointer to some specification that happens
//! to be full of zeroes. Therefore it is simple to test whether a glue parameter
//! is zero or not.
//!
//! ## §1045
//!
//! Having [`font_glue`] allocated for each text font saves both time and memory.
//! If any of the three spacing parameters are subsequently changed by the
//! use of `\fontdimen`, the [`find_font_dimen`] procedure deallocates the
//! [`font_glue`] specification allocated here.
//!
//! ## §1048
//!
//! Whew—that covers the main loop. We can now proceed at a leisurely
//! pace through the other combinations of possibilities.
//!
//! ## §1049
//!
//! Here is a list of cases where the user has probably gotten into or out of math
//! mode by mistake. TeX will insert a dollar sign and rescan the current token.
//!
//! ## §1051
//!
//! When erroneous situations arise, TeX usually issues an error message
//! specific to the particular error. For example, ‘`\noalign`’ should
//! not appear in any mode, since it is recognized by the [`align_peek`] routine
//! in all of its legitimate appearances; a special error message is given
//! when ‘`\noalign`’ occurs elsewhere. But sometimes the most appropriate
//! error message is simply that the user is not allowed to do what he or she
//! has attempted. For example, ‘`\moveleft`’ is allowed only in vertical mode,
//! and ‘`\lower`’ only in non-vertical modes.  Such cases are enumerated
//! here and in the other sections referred to under ‘See also ….’
//!
//! ## §1055
//!
//! Either `\dump` or `\end` will cause [`main_control`] to enter the
//! endgame, since both of them have ‘[`stop`]’ as their command code.
//!
//! [`align_peek`]: crate::Tex::align_peek
//! [`cur_l`]: field@crate::paragraph::hyphenate::Hyphenator::cur_l
//! [`cur_q`]: field@crate::paragraph::hyphenate::Hyphenator::cur_q
//! [`cur_r`]: field@crate::paragraph::hyphenate::Hyphenator::cur_r
//! [`find_font_dimen`]: crate::Tex::find_font_dimen
//! [`font_glue`]: field@crate::fonts::Fonts::font_glue
//! [`get_x_token`]: crate::Tex::get_x_token
//! [`lig_stack`]: field@crate::paragraph::hyphenate::Hyphenator::lig_stack
//! [`link(cur_q)`]: crate::memory::Memory::link
//! [`main_control`]: crate::Tex::main_control
//! [`read_font_info`]: crate::Tex::read_font_info
//! [`reconstitute`]: crate::Tex::reconstitute
//! [`sf_code(cur_chr)`]: crate::equivalents::Equivalents::sf_code
//! [`space_factor`]: crate::modes::SemanticNest::space_factor
//! [`stop`]: crate::commands::STOP

use crate::Tex;
use crate::config::MEM_BOT;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MIN_QUARTERWORD};
use crate::memory::nodes::{COND_MATH_GLUE, SMALL_NODE_SIZE, Type};
use crate::commands::{CHAR_GIVEN, CHAR_NUM, LETTER, NO_BOUNDARY, OTHER_CHAR, SPACER};
use crate::modes::{HMODE, VMODE};
use crate::equivalents::{SPACE_SKIP_CODE, XSPACE_SKIP_CODE};
use crate::equivalents::groups::{MATH_SHIFT_GROUP, SEMI_SIMPLE_GROUP, SIMPLE_GROUP, VCENTER_GROUP};
use crate::input::{EVERY_JOB_TEXT, EVERY_VBOX_TEXT};
use crate::fonts::{EXTRA_SPACE_CODE, InternalFontNumber, LIG_TAG, NON_ADDRESS, SPACE_CODE};
use pascal_rt::zero;

/// The chief executive: what each command does in each mode.
pub struct MainControl {
    /// Box to be placed into its context.
    ///
    /// §1077
    pub cur_box: Pointer,
    /// Zero, or a saved token.
    ///
    /// §1269
    pub after_token: i32,
    /// The current font.
    ///
    /// §1035
    pub main_f: InternalFontNumber,
    /// Character information bytes for [`cur_l`].
    ///
    /// §1035
    ///
    /// [`cur_l`]: field@crate::paragraph::hyphenate::Hyphenator::cur_l
    pub main_i: FourQuarters,
    /// Ligature/kern command.
    ///
    /// §1035
    pub main_j: FourQuarters,
    /// Index into [`font_info`].
    ///
    /// §1035
    ///
    /// [`font_info`]: field@crate::fonts::Fonts::font_info
    pub main_k: i32,
    /// Temporary register for list manipulation.
    ///
    /// §1035
    pub main_p: Pointer,
    /// Space factor value.
    ///
    /// §1035
    pub main_s: i32,
    /// Boundary character of current font, or `non_char`.
    ///
    /// §1035
    pub bchar: i32,
    /// Nonexistent character matching [`bchar`], or `non_char`.
    ///
    /// §1035
    ///
    /// [`bchar`]: field@crate::build::control::MainControl::bchar
    pub false_bchar: i32,
    /// Should the left boundary be ignored?
    ///
    /// §1035
    pub cancel_boundary: bool,
    /// Should we insert a discretionary node?
    ///
    /// §1035
    pub ins_disc: bool,
}

impl Default for MainControl {
    fn default() -> Self {
        MainControl {
            cur_box: Pointer(0),
            after_token: 0,
            main_f: InternalFontNumber(0),
            main_i: zero(),
            main_j: zero(),
            main_k: 0,
            main_p: Pointer(0),
            main_s: 0,
            bchar: 0,
            false_bchar: 0,
            cancel_boundary: false,
            ins_disc: false,
        }
    }
}

/// # The chief executive: what each command does in each mode
///
/// See [`build::control`](crate::build::control).
impl Tex {
    /// Handle spaces when `space_factor<>1000`.
    ///
    /// §1046
    pub fn app_space(&mut self) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        if self.modes.space_factor() >= 2000 && self.equivalents.xspace_skip() != MEM_BOT
        {
            q = self.new_param_glue(XSPACE_SKIP_CODE)?;
        } else {
            if self.equivalents.space_skip() != MEM_BOT {
                self.control.main_p = self.equivalents.space_skip();
            } else {
                self.control.main_p = self
                    .fonts
                    .font_glue[self.equivalents.cur_font().index()];
                if self.control.main_p == 0 {
                    self.control.main_p = self.new_spec(Pointer(MEM_BOT))?;
                    self.control.main_k = self
                        .fonts
                        .param_base[self.equivalents.cur_font().index()] + SPACE_CODE;
                    self.memory
                        .set_width(
                            self.control.main_p,
                            Scaled(
                                self.fonts.font_info[self.control.main_k as usize].int(),
                            ),
                        );
                    self.memory
                        .set_stretch(
                            self.control.main_p,
                            Scaled(
                                self
                                    .fonts
                                    .font_info[(self.control.main_k + 1) as usize]
                                    .int(),
                            ),
                        );
                    self.memory
                        .set_shrink(
                            self.control.main_p,
                            Scaled(
                                self
                                    .fonts
                                    .font_info[(self.control.main_k + 2) as usize]
                                    .int(),
                            ),
                        );
                    self.fonts.font_glue[self.equivalents.cur_font().index()] = self
                        .control
                        .main_p;
                }
            };
            self.control.main_p = self.new_spec(self.control.main_p)?;
            if self.modes.space_factor() >= 2000 {
                self.memory
                    .set_width(
                        self.control.main_p,
                        self.memory.width(self.control.main_p)
                            + Scaled(
                                self
                                    .fonts
                                    .font_info[(EXTRA_SPACE_CODE
                                        + self
                                            .fonts
                                            .param_base[self.equivalents.cur_font().index()]) as usize]
                                    .int(),
                            ),
                    );
            }
            let t0 = self
                .arith
                .xn_over_d(
                    self.memory.stretch(self.control.main_p),
                    self.modes.space_factor(),
                    1000,
                );
            self.memory.set_stretch(self.control.main_p, t0);
            let t1 = self
                .arith
                .xn_over_d(
                    self.memory.shrink(self.control.main_p),
                    1000,
                    self.modes.space_factor(),
                );
            self.memory.set_shrink(self.control.main_p, t1);
            q = self.new_glue(self.control.main_p)?;
            self.memory.set_glue_ref_count(self.control.main_p, Pointer(0));
        };
        self.memory.set_link(self.modes.tail(), q);
        self.modes.set_tail(q);
        Ok(())
    }

    /// §1050
    pub fn insert_dollar_sign(&mut self) -> Result<(), Exit> {
        self.back_input()?;
        self.input.cur_tok = 804;
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
        self.printer.print(1019, &mut self.equivalents, &mut self.strings);
        self.errors.help_ptr = 2;
        self.errors.help_line[1] = StrNumber(1020);
        self.errors.help_line[0] = StrNumber(1021);
        self.ins_error()?;
        Ok(())
    }

    /// The ‘`you_cant`’ procedure prints a line saying that the current command
    /// is illegal in the current mode; it identifies these things symbolically.
    ///
    /// §1052
    pub fn you_cant(&mut self) {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
        self.printer.print(684, &mut self.equivalents, &mut self.strings);
        self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
        self.printer.print(1022, &mut self.equivalents, &mut self.strings);
        self.equivalents
            .print_mode(self.modes.mode(), &mut self.printer, &mut self.strings);
    }

    /// §1053
    pub fn report_illegal_case(&mut self) -> Result<(), Exit> {
        self.you_cant();
        self.errors.help_ptr = 4;
        self.errors.help_line[3] = StrNumber(1023);
        self.errors.help_line[2] = StrNumber(1024);
        self.errors.help_line[1] = StrNumber(1025);
        self.errors.help_line[0] = StrNumber(1026);
        self.error()?;
        Ok(())
    }

    /// Some operations are allowed only in privileged modes, i.e., in cases
    /// that `mode>0`. The `privileged` function is used to detect violations
    /// of this rule; it issues an error message and returns `false` if the
    /// current [`mode`] is negative.
    ///
    /// §1054
    ///
    /// [`mode`]: crate::modes::SemanticNest::mode
    pub fn privileged(&mut self) -> Result<bool, Exit> {
        let mut ret: bool = false;
        if self.modes.mode() > 0 {
            ret = true;
        } else {
            self.report_illegal_case()?;
            ret = false;
        };
        Ok(ret)
    }

    /// Do this when `\end` or `\dump` occurs.
    ///
    /// We don’t want to leave [`main_control`] immediately when a [`stop`] command
    /// is sensed, because it may be necessary to invoke an `\output` routine
    /// several times before things really grind to a halt. (The output routine
    /// might even say ‘`\gdef\end{...}`’, to prolong the life of the job.)
    /// Therefore `its_all_over` is `true` only when the current page
    /// and contribution list are empty, and when the last output was not a
    /// “dead cycle.”
    ///
    /// §1057
    ///
    /// [`main_control`]: crate::Tex::main_control
    /// [`stop`]: crate::commands::STOP
    pub fn its_all_over(&mut self) -> Result<bool, Exit> {
        let mut ret: bool = false;
        if self.privileged()? {
            if 4999997 == self.page.page_tail && self.modes.head() == self.modes.tail()
                && self.dvi.dead_cycles == 0
            {
                ret = true;
                return Ok(ret);
            }
            self.back_input()?;
            let t0 = self.new_null_box()?;
            self.memory.set_link(self.modes.tail(), t0);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.memory.set_width(self.modes.tail(), self.equivalents.hsize());
            let t1 = self.new_glue(Pointer(8))?;
            self.memory.set_link(self.modes.tail(), t1);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            let t2 = self.new_penalty(-1073741824)?;
            self.memory.set_link(self.modes.tail(), t2);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.build_page()?;
        }
        ret = false;
        Ok(ret)
    }

    /// Governs TeX’s activities.
    ///
    /// We shall concentrate first on the inner loop of `main_control`, deferring
    /// consideration of the other cases until later.
    ///
    /// §1033
    pub fn main_control(&mut self) -> Result<(), Exit> {
        let mut t: i32 = 0;
        if self.equivalents.every_job() != 0 {
            self.begin_token_list(
                Pointer(self.equivalents.every_job()),
                EVERY_JOB_TEXT,
            )?;
        }
        'l60_loop: loop {
            'l120: {
                self.get_x_token()?;
                'l21_loop: loop {
                    'l70: {
                        if self.errors.interrupt != 0 {
                            if self.errors.ok_to_interrupt {
                                self.back_input()?;
                                if self.errors.interrupt != 0 {
                                    self.pause_for_instructions()?;
                                }
                                continue 'l60_loop;
                            }
                        }
                        if self.equivalents.tracing_commands() > 0 {
                            self.show_cur_cmd_chr();
                        }
                        match (self.modes.mode()).abs() + self.input.cur_cmd.0 {
                            113 | 114 | 170 => {
                                break 'l70;
                            }
                            118 => {
                                self.scan_char_num()?;
                                self.input.cur_chr = self.scanner.cur_val;
                                break 'l70;
                            }
                            167 => {
                                self.get_x_token()?;
                                if self.input.cur_cmd == LETTER
                                    || self.input.cur_cmd == OTHER_CHAR
                                    || self.input.cur_cmd == CHAR_GIVEN
                                    || self.input.cur_cmd == CHAR_NUM
                                {
                                    self.control.cancel_boundary = true;
                                }
                                continue 'l21_loop;
                            }
                            112 => {
                                if self.modes.space_factor() == 1000 {
                                    break 'l120;
                                } else {
                                    self.app_space()?;
                                };
                            }
                            166 | 267 => {
                                break 'l120;
                            }
                            1 | 102 | 203 | 11 | 213 | 268 => {}
                            40 | 141 | 242 => {
                                loop {
                                    self.get_x_token()?;
                                    if self.input.cur_cmd != SPACER {
                                        break;
                                    }
                                };
                                continue 'l21_loop;
                            }
                            15 => {
                                if self.its_all_over()? {
                                    return Ok(());
                                }
                            }
                            23 | 123 | 224 | 71 | 172 | 273 | 39 | 45 | 49 | 150 | 7
                            | 108 | 209 => {
                                self.report_illegal_case()?;
                            }
                            8 | 109 | 9 | 110 | 18 | 119 | 70 | 171 | 51 | 152 | 16 | 117
                            | 50 | 151 | 53 | 154 | 67 | 168 | 54 | 155 | 55 | 156 | 57
                            | 158 | 56 | 157 | 31 | 132 | 52 | 153 | 29 | 130 | 47 | 148
                            | 212 | 216 | 217 | 230 | 227 | 236 | 239 => {
                                self.insert_dollar_sign()?;
                            }
                            37 | 137 | 238 => {
                                let t5 = self.scan_rule_spec()?;
                                self.memory.set_link(self.modes.tail(), t5);
                                self.modes.set_tail(self.memory.link(self.modes.tail()));
                                if (self.modes.mode()).abs() == VMODE {
                                    self.modes.set_prev_depth(-65536000);
                                } else if (self.modes.mode()).abs() == HMODE {
                                    self.modes.set_space_factor(1000);
                                }
                            }
                            28 | 128 | 229 | 231 => {
                                self.append_glue()?;
                            }
                            30 | 131 | 232 | 233 => {
                                self.append_kern()?;
                            }
                            2 | 103 => {
                                self.groups.new_save_level(SIMPLE_GROUP)?;
                            }
                            62 | 163 | 264 => {
                                self.groups.new_save_level(SEMI_SIMPLE_GROUP)?;
                            }
                            63 | 164 | 265 => {
                                if self.groups.cur_group == SEMI_SIMPLE_GROUP {
                                    self.unsave()?;
                                } else {
                                    self.off_save()?;
                                };
                            }
                            3 | 104 | 205 => {
                                self.handle_right_brace()?;
                            }
                            22 | 124 | 225 => {
                                t = self.input.cur_chr;
                                self.scan_dimen(false, false, false)?;
                                if t == 0 {
                                    self.scan_box(self.scanner.cur_val)?;
                                } else {
                                    self.scan_box(-self.scanner.cur_val)?;
                                };
                            }
                            32 | 133 | 234 => {
                                self.scan_box(1073742237 + self.input.cur_chr)?;
                            }
                            21 | 122 | 223 => {
                                self.begin_box(0)?;
                            }
                            44 => {
                                self.new_graf(self.input.cur_chr > 0)?;
                            }
                            12 | 13 | 17 | 69 | 4 | 24 | 36 | 46 | 48 | 27 | 34 | 65
                            | 66 => {
                                self.back_input()?;
                                self.new_graf(true)?;
                            }
                            145 | 246 => {
                                self.indent_in_hmode()?;
                            }
                            14 => {
                                self.equivalents
                                    .normal_paragraph(&mut self.groups, &mut self.memory)?;
                                if self.modes.mode() > 0 {
                                    self.build_page()?;
                                }
                            }
                            115 => {
                                if self.input.align_state < 0 {
                                    self.off_save()?;
                                }
                                self.end_graf()?;
                                if self.modes.mode() == VMODE {
                                    self.build_page()?;
                                }
                            }
                            116 | 129 | 138 | 126 | 134 => {
                                self.head_for_vmode()?;
                            }
                            38 | 139 | 240 | 140 | 241 => {
                                self.begin_insert_or_adjust()?;
                            }
                            19 | 120 | 221 => {
                                self.make_mark()?;
                            }
                            43 | 144 | 245 => {
                                self.append_penalty()?;
                            }
                            26 | 127 | 228 => {
                                self.delete_last()?;
                            }
                            25 | 125 | 226 => {
                                self.unpackage()?;
                            }
                            146 => {
                                self.append_italic_correction()?;
                            }
                            247 => {
                                let t6 = self.new_kern(Scaled(0))?;
                                self.memory.set_link(self.modes.tail(), t6);
                                self.modes.set_tail(self.memory.link(self.modes.tail()));
                            }
                            149 | 250 => {
                                self.append_discretionary()?;
                            }
                            147 => {
                                self.make_accent()?;
                            }
                            6 | 107 | 208 | 5 | 106 | 207 => {
                                self.align_error()?;
                            }
                            35 | 136 | 237 => {
                                self.no_align_error()?;
                            }
                            64 | 165 | 266 => {
                                self.omit_error()?;
                            }
                            33 | 135 => {
                                self.init_align()?;
                            }
                            235 => {
                                if self.privileged()? {
                                    if self.groups.cur_group == MATH_SHIFT_GROUP {
                                        self.init_align()?;
                                    } else {
                                        self.off_save()?;
                                    };
                                }
                            }
                            10 | 111 => {
                                self.do_endv()?;
                            }
                            68 | 169 | 270 => {
                                self.cs_error()?;
                            }
                            105 => {
                                self.init_math()?;
                            }
                            251 => {
                                if self.privileged()? {
                                    if self.groups.cur_group == MATH_SHIFT_GROUP {
                                        self.start_eq_no()?;
                                    } else {
                                        self.off_save()?;
                                    };
                                }
                            }
                            204 => {
                                let t7 = self.new_noad()?;
                                self.memory.set_link(self.modes.tail(), t7);
                                self.modes.set_tail(self.memory.link(self.modes.tail()));
                                self.back_input()?;
                                self.scan_math(self.modes.tail() + 1)?;
                            }
                            214 | 215 | 271 => {
                                self.set_math_char(
                                    self.equivalents.math_code(self.input.cur_chr),
                                )?;
                            }
                            219 => {
                                self.scan_char_num()?;
                                self.input.cur_chr = self.scanner.cur_val;
                                self.set_math_char(
                                    self.equivalents.math_code(self.input.cur_chr),
                                )?;
                            }
                            220 => {
                                self.scan_fifteen_bit_int()?;
                                self.set_math_char(self.scanner.cur_val)?;
                            }
                            272 => {
                                self.set_math_char(self.input.cur_chr)?;
                            }
                            218 => {
                                self.scan_twenty_seven_bit_int()?;
                                self.set_math_char(self.scanner.cur_val / 4096)?;
                            }
                            253 => {
                                let t8 = self.new_noad()?;
                                self.memory.set_link(self.modes.tail(), t8);
                                self.modes.set_tail(self.memory.link(self.modes.tail()));
                                self.memory
                                    .set_type(self.modes.tail(), Type(self.input.cur_chr));
                                self.scan_math(self.modes.tail() + 1)?;
                            }
                            254 => {
                                self.math_limit_switch()?;
                            }
                            269 => {
                                self.math_radical()?;
                            }
                            248 | 249 => {
                                self.math_ac()?;
                            }
                            259 => {
                                self.scan_spec(VCENTER_GROUP, false)?;
                                self.equivalents
                                    .normal_paragraph(&mut self.groups, &mut self.memory)?;
                                self.push_nest()?;
                                self.modes.set_mode(-1);
                                self.modes.set_prev_depth(-65536000);
                                if self.equivalents.every_vbox() != 0 {
                                    self.begin_token_list(
                                        self.equivalents.every_vbox(),
                                        EVERY_VBOX_TEXT,
                                    )?;
                                }
                            }
                            256 => {
                                let t9 = self.new_style(self.input.cur_chr)?;
                                self.memory.set_link(self.modes.tail(), t9);
                                self.modes.set_tail(self.memory.link(self.modes.tail()));
                            }
                            258 => {
                                let t10 = self.new_glue(Pointer(MEM_BOT))?;
                                self.memory.set_link(self.modes.tail(), t10);
                                self.modes.set_tail(self.memory.link(self.modes.tail()));
                                self.memory.set_subtype(self.modes.tail(), COND_MATH_GLUE);
                            }
                            257 => {
                                self.append_choices()?;
                            }
                            211 | 210 => {
                                self.sub_sup()?;
                            }
                            255 => {
                                self.math_fraction()?;
                            }
                            252 => {
                                self.math_left_right()?;
                            }
                            206 => {
                                if self.groups.cur_group == MATH_SHIFT_GROUP {
                                    self.after_math()?;
                                } else {
                                    self.off_save()?;
                                };
                            }
                            72 | 173 | 274 | 73 | 174 | 275 | 74 | 175 | 276 | 75 | 176
                            | 277 | 76 | 177 | 278 | 77 | 178 | 279 | 78 | 179 | 280 | 79
                            | 180 | 281 | 80 | 181 | 282 | 81 | 182 | 283 | 82 | 183
                            | 284 | 83 | 184 | 285 | 84 | 185 | 286 | 85 | 186 | 287 | 86
                            | 187 | 288 | 87 | 188 | 289 | 88 | 189 | 290 | 89 | 190
                            | 291 | 90 | 191 | 292 | 91 | 192 | 293 | 92 | 193 | 294 | 93
                            | 194 | 295 | 94 | 195 | 296 | 95 | 196 | 297 | 96 | 197
                            | 298 | 97 | 198 | 299 | 98 | 199 | 300 | 99 | 200 | 301
                            | 100 | 201 | 302 | 101 | 202 | 303 => {
                                self.prefixed_command()?;
                            }
                            41 | 142 | 243 => {
                                self.get_token()?;
                                self.control.after_token = self.input.cur_tok;
                            }
                            42 | 143 | 244 => {
                                self.get_token()?;
                                self.groups.save_for_after(self.input.cur_tok)?;
                            }
                            61 | 162 | 263 => {
                                self.open_or_close_in()?;
                            }
                            59 | 160 | 261 => {
                                self.issue_message()?;
                            }
                            58 | 159 | 260 => {
                                self.shift_case()?;
                            }
                            20 | 121 | 222 => {
                                self.show_whatever()?;
                            }
                            60 | 161 | 262 => {
                                self.do_extension()?;
                            }
                            _ => {}
                        };
                        continue 'l60_loop;
                    };
                    let mut machine0_at = 3;
                    'machine0: loop {
                        match machine0_at {
                            3 => {
                                self.control.main_s = self
                                    .equivalents
                                    .sf_code(self.input.cur_chr);
                                if self.control.main_s == 1000 {
                                    self.modes.set_space_factor(1000);
                                } else if self.control.main_s < 1000 {
                                    if self.control.main_s > 0 {
                                        self.modes.set_space_factor(self.control.main_s);
                                    }
                                } else if self.modes.space_factor() < 1000 {
                                    self.modes.set_space_factor(1000);
                                } else {
                                    self.modes.set_space_factor(self.control.main_s);
                                };
                                self.control.main_f = self.equivalents.cur_font();
                                self.control.bchar = self
                                    .fonts
                                    .font_bchar[self.control.main_f.index()] as i32;
                                self.control.false_bchar = self
                                    .fonts
                                    .font_false_bchar[self.control.main_f.index()] as i32;
                                if self.modes.mode() > 0 {
                                    if self.equivalents.language() != self.modes.clang() {
                                        self.fix_language()?;
                                    }
                                }
                                self.hyphenator.lig_stack = self.memory.avail;
                                if self.hyphenator.lig_stack == 0 {
                                    self.hyphenator.lig_stack = self.get_avail()?;
                                } else {
                                    self.memory.avail = self
                                        .memory
                                        .link(self.hyphenator.lig_stack);
                                    self.memory.set_link(self.hyphenator.lig_stack, Pointer(0));
                                    self.memory.dyn_used += 1;
                                };
                                self.memory
                                    .set_type(
                                        self.hyphenator.lig_stack,
                                        Type(self.control.main_f.0),
                                    );
                                self.hyphenator.cur_l = self.input.cur_chr;
                                self.memory
                                    .set_subtype(
                                        self.hyphenator.lig_stack,
                                        self.hyphenator.cur_l,
                                    );
                                self.hyphenator.cur_q = self.modes.tail();
                                if self.control.cancel_boundary {
                                    self.control.cancel_boundary = false;
                                    self.control.main_k = NON_ADDRESS;
                                } else {
                                    self.control.main_k = self
                                        .fonts
                                        .bchar_label[self.control.main_f.index()];
                                };
                                if self.control.main_k == NON_ADDRESS {
                                    machine0_at = 7;
                                    continue 'machine0;
                                }
                                self.hyphenator.cur_r = self.hyphenator.cur_l;
                                self.hyphenator.cur_l = 256;
                                machine0_at = 11;
                                continue 'machine0;
                            }
                            4 => {
                                if self.hyphenator.cur_l < 256 {
                                    if self.memory.link(self.hyphenator.cur_q) > 0 {
                                        if self.memory.subtype(self.modes.tail())
                                            == self.fonts.hyphen_char[self.control.main_f.index()]
                                        {
                                            self.control.ins_disc = true;
                                        }
                                    }
                                    if self.hyphenator.ligature_present {
                                        self.control.main_p = self
                                            .new_ligature(
                                                self.control.main_f,
                                                self.hyphenator.cur_l,
                                                self.memory.link(self.hyphenator.cur_q),
                                            )?;
                                        if self.hyphenator.lft_hit {
                                            self.memory.set_subtype(self.control.main_p, 2);
                                            self.hyphenator.lft_hit = false;
                                        }
                                        if self.hyphenator.rt_hit {
                                            if self.hyphenator.lig_stack == 0 {
                                                self.memory
                                                    .set_subtype(
                                                        self.control.main_p,
                                                        self.memory.subtype(self.control.main_p) + 1,
                                                    );
                                                self.hyphenator.rt_hit = false;
                                            }
                                        }
                                        self.memory
                                            .set_link(self.hyphenator.cur_q, self.control.main_p);
                                        self.modes.set_tail(self.control.main_p);
                                        self.hyphenator.ligature_present = false;
                                    }
                                    if self.control.ins_disc {
                                        self.control.ins_disc = false;
                                        if self.modes.mode() > 0 {
                                            let t1 = self.new_disc()?;
                                            self.memory.set_link(self.modes.tail(), t1);
                                            self.modes.set_tail(self.memory.link(self.modes.tail()));
                                        }
                                    }
                                }
                                machine0_at = 5;
                            }
                            5 => {
                                if self.hyphenator.lig_stack == 0 {
                                    continue 'l21_loop;
                                }
                                self.hyphenator.cur_q = self.modes.tail();
                                self.hyphenator.cur_l = self
                                    .memory
                                    .subtype(self.hyphenator.lig_stack);
                                machine0_at = 6;
                            }
                            6 => {
                                if !self.memory.is_char_node(self.hyphenator.lig_stack) {
                                    machine0_at = 13;
                                    continue 'machine0;
                                }
                                machine0_at = 7;
                            }
                            7 => {
                                if self.input.cur_chr
                                    < self.fonts.font_bc[self.control.main_f.index()] as i32
                                    || self.input.cur_chr
                                        > self.fonts.font_ec[self.control.main_f.index()] as i32
                                {
                                    self.char_warning(self.control.main_f, self.input.cur_chr);
                                    self.memory
                                        .set_link(self.hyphenator.lig_stack, self.memory.avail);
                                    self.memory.avail = self.hyphenator.lig_stack;
                                    self.memory.dyn_used -= 1;
                                    continue 'l60_loop;
                                }
                                self.control.main_i = self
                                    .fonts
                                    .font_info[(self
                                        .fonts
                                        .char_base[self.control.main_f.index()]
                                        + self.hyphenator.cur_l) as usize]
                                    .qqqq();
                                if !(self.control.main_i.b0 as i32 > MIN_QUARTERWORD) {
                                    self.char_warning(self.control.main_f, self.input.cur_chr);
                                    self.memory
                                        .set_link(self.hyphenator.lig_stack, self.memory.avail);
                                    self.memory.avail = self.hyphenator.lig_stack;
                                    self.memory.dyn_used -= 1;
                                    continue 'l60_loop;
                                }
                                self.memory
                                    .set_link(self.modes.tail(), self.hyphenator.lig_stack);
                                self.modes.set_tail(self.hyphenator.lig_stack);
                                machine0_at = 8;
                            }
                            8 => {
                                self.get_next()?;
                                if self.input.cur_cmd == LETTER {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.input.cur_cmd == OTHER_CHAR {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.input.cur_cmd == CHAR_GIVEN {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                self.x_token()?;
                                if self.input.cur_cmd == LETTER {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.input.cur_cmd == OTHER_CHAR {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.input.cur_cmd == CHAR_GIVEN {
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.input.cur_cmd == CHAR_NUM {
                                    self.scan_char_num()?;
                                    self.input.cur_chr = self.scanner.cur_val;
                                    machine0_at = 9;
                                    continue 'machine0;
                                }
                                if self.input.cur_cmd == NO_BOUNDARY {
                                    self.control.bchar = 256;
                                }
                                self.hyphenator.cur_r = self.control.bchar;
                                self.hyphenator.lig_stack = Pointer(0);
                                machine0_at = 10;
                                continue 'machine0;
                            }
                            9 => {
                                self.control.main_s = self
                                    .equivalents
                                    .sf_code(self.input.cur_chr);
                                if self.control.main_s == 1000 {
                                    self.modes.set_space_factor(1000);
                                } else if self.control.main_s < 1000 {
                                    if self.control.main_s > 0 {
                                        self.modes.set_space_factor(self.control.main_s);
                                    }
                                } else if self.modes.space_factor() < 1000 {
                                    self.modes.set_space_factor(1000);
                                } else {
                                    self.modes.set_space_factor(self.control.main_s);
                                };
                                self.hyphenator.lig_stack = self.memory.avail;
                                if self.hyphenator.lig_stack == 0 {
                                    self.hyphenator.lig_stack = self.get_avail()?;
                                } else {
                                    self.memory.avail = self
                                        .memory
                                        .link(self.hyphenator.lig_stack);
                                    self.memory.set_link(self.hyphenator.lig_stack, Pointer(0));
                                    self.memory.dyn_used += 1;
                                };
                                self.memory
                                    .set_type(
                                        self.hyphenator.lig_stack,
                                        Type(self.control.main_f.0),
                                    );
                                self.hyphenator.cur_r = self.input.cur_chr;
                                self.memory
                                    .set_subtype(
                                        self.hyphenator.lig_stack,
                                        self.hyphenator.cur_r,
                                    );
                                if self.hyphenator.cur_r == self.control.false_bchar {
                                    self.hyphenator.cur_r = 256;
                                }
                                machine0_at = 10;
                            }
                            10 => {
                                if self.control.main_i.b2 as i32 % 4 != LIG_TAG {
                                    machine0_at = 4;
                                    continue 'machine0;
                                }
                                if self.hyphenator.cur_r == 256 {
                                    machine0_at = 4;
                                    continue 'machine0;
                                }
                                self.control.main_k = self
                                    .fonts
                                    .lig_kern_base[self.control.main_f.index()]
                                    + self.control.main_i.b3 as i32;
                                self.control.main_j = self
                                    .fonts
                                    .font_info[self.control.main_k as usize]
                                    .qqqq();
                                if self.control.main_j.b0 as i32 <= 128 {
                                    machine0_at = 12;
                                    continue 'machine0;
                                }
                                self.control.main_k = self
                                    .fonts
                                    .lig_kern_base[self.control.main_f.index()]
                                    + 256 * self.control.main_j.b2 as i32
                                    + self.control.main_j.b3 as i32;
                                machine0_at = 11;
                            }
                            11 => {
                                self.control.main_j = self
                                    .fonts
                                    .font_info[self.control.main_k as usize]
                                    .qqqq();
                                machine0_at = 12;
                            }
                            12 => {
                                if self.control.main_j.b1 as i32 == self.hyphenator.cur_r {
                                    if self.control.main_j.b0 as i32 <= 128 {
                                        if self.control.main_j.b2 as i32 >= 128 {
                                            if self.hyphenator.cur_l < 256 {
                                                if self.memory.link(self.hyphenator.cur_q) > 0 {
                                                    if self.memory.subtype(self.modes.tail())
                                                        == self.fonts.hyphen_char[self.control.main_f.index()]
                                                    {
                                                        self.control.ins_disc = true;
                                                    }
                                                }
                                                if self.hyphenator.ligature_present {
                                                    self.control.main_p = self
                                                        .new_ligature(
                                                            self.control.main_f,
                                                            self.hyphenator.cur_l,
                                                            self.memory.link(self.hyphenator.cur_q),
                                                        )?;
                                                    if self.hyphenator.lft_hit {
                                                        self.memory.set_subtype(self.control.main_p, 2);
                                                        self.hyphenator.lft_hit = false;
                                                    }
                                                    if self.hyphenator.rt_hit {
                                                        if self.hyphenator.lig_stack == 0 {
                                                            self.memory
                                                                .set_subtype(
                                                                    self.control.main_p,
                                                                    self.memory.subtype(self.control.main_p) + 1,
                                                                );
                                                            self.hyphenator.rt_hit = false;
                                                        }
                                                    }
                                                    self.memory
                                                        .set_link(self.hyphenator.cur_q, self.control.main_p);
                                                    self.modes.set_tail(self.control.main_p);
                                                    self.hyphenator.ligature_present = false;
                                                }
                                                if self.control.ins_disc {
                                                    self.control.ins_disc = false;
                                                    if self.modes.mode() > 0 {
                                                        let t2 = self.new_disc()?;
                                                        self.memory.set_link(self.modes.tail(), t2);
                                                        self.modes.set_tail(self.memory.link(self.modes.tail()));
                                                    }
                                                }
                                            }
                                            let t3 = self
                                                .new_kern(
                                                    Scaled(
                                                        self
                                                            .fonts
                                                            .font_info[(self
                                                                .fonts
                                                                .kern_base[self.control.main_f.index()]
                                                                + 256 * self.control.main_j.b2 as i32
                                                                + self.control.main_j.b3 as i32) as usize]
                                                            .int(),
                                                    ),
                                                )?;
                                            self.memory.set_link(self.modes.tail(), t3);
                                            self.modes.set_tail(self.memory.link(self.modes.tail()));
                                            machine0_at = 5;
                                            continue 'machine0;
                                        }
                                        if self.hyphenator.cur_l == 256 {
                                            self.hyphenator.lft_hit = true;
                                        } else if self.hyphenator.lig_stack == 0 {
                                            self.hyphenator.rt_hit = true;
                                        }
                                        if self.errors.interrupt != 0 {
                                            self.pause_for_instructions()?;
                                        }
                                        match self.control.main_j.b2 as i32 {
                                            1 | 5 => {
                                                self.hyphenator.cur_l = self.control.main_j.b3 as i32;
                                                self.control.main_i = self
                                                    .fonts
                                                    .font_info[(self
                                                        .fonts
                                                        .char_base[self.control.main_f.index()]
                                                        + self.hyphenator.cur_l) as usize]
                                                    .qqqq();
                                                self.hyphenator.ligature_present = true;
                                            }
                                            2 | 6 => {
                                                self.hyphenator.cur_r = self.control.main_j.b3 as i32;
                                                if self.hyphenator.lig_stack == 0 {
                                                    self.hyphenator.lig_stack = self
                                                        .new_lig_item(self.hyphenator.cur_r)?;
                                                    self.control.bchar = 256;
                                                } else if self
                                                    .memory
                                                    .is_char_node(self.hyphenator.lig_stack)
                                                {
                                                    self.control.main_p = self.hyphenator.lig_stack;
                                                    self.hyphenator.lig_stack = self
                                                        .new_lig_item(self.hyphenator.cur_r)?;
                                                    self.memory
                                                        .set_lig_ptr(
                                                            self.hyphenator.lig_stack,
                                                            self.control.main_p,
                                                        );
                                                } else {
                                                    self.memory
                                                        .set_subtype(
                                                            self.hyphenator.lig_stack,
                                                            self.hyphenator.cur_r,
                                                        );
                                                };
                                            }
                                            3 => {
                                                self.hyphenator.cur_r = self.control.main_j.b3 as i32;
                                                self.control.main_p = self.hyphenator.lig_stack;
                                                self.hyphenator.lig_stack = self
                                                    .new_lig_item(self.hyphenator.cur_r)?;
                                                self.memory
                                                    .set_link(self.hyphenator.lig_stack, self.control.main_p);
                                            }
                                            7 | 11 => {
                                                if self.hyphenator.cur_l < 256 {
                                                    if self.memory.link(self.hyphenator.cur_q) > 0 {
                                                        if self.memory.subtype(self.modes.tail())
                                                            == self.fonts.hyphen_char[self.control.main_f.index()]
                                                        {
                                                            self.control.ins_disc = true;
                                                        }
                                                    }
                                                    if self.hyphenator.ligature_present {
                                                        self.control.main_p = self
                                                            .new_ligature(
                                                                self.control.main_f,
                                                                self.hyphenator.cur_l,
                                                                self.memory.link(self.hyphenator.cur_q),
                                                            )?;
                                                        if self.hyphenator.lft_hit {
                                                            self.memory.set_subtype(self.control.main_p, 2);
                                                            self.hyphenator.lft_hit = false;
                                                        }
                                                        if false {
                                                            if self.hyphenator.lig_stack == 0 {
                                                                self.memory
                                                                    .set_subtype(
                                                                        self.control.main_p,
                                                                        self.memory.subtype(self.control.main_p) + 1,
                                                                    );
                                                                self.hyphenator.rt_hit = false;
                                                            }
                                                        }
                                                        self.memory
                                                            .set_link(self.hyphenator.cur_q, self.control.main_p);
                                                        self.modes.set_tail(self.control.main_p);
                                                        self.hyphenator.ligature_present = false;
                                                    }
                                                    if self.control.ins_disc {
                                                        self.control.ins_disc = false;
                                                        if self.modes.mode() > 0 {
                                                            let t4 = self.new_disc()?;
                                                            self.memory.set_link(self.modes.tail(), t4);
                                                            self.modes.set_tail(self.memory.link(self.modes.tail()));
                                                        }
                                                    }
                                                }
                                                self.hyphenator.cur_q = self.modes.tail();
                                                self.hyphenator.cur_l = self.control.main_j.b3 as i32;
                                                self.control.main_i = self
                                                    .fonts
                                                    .font_info[(self
                                                        .fonts
                                                        .char_base[self.control.main_f.index()]
                                                        + self.hyphenator.cur_l) as usize]
                                                    .qqqq();
                                                self.hyphenator.ligature_present = true;
                                            }
                                            _ => {
                                                self.hyphenator.cur_l = self.control.main_j.b3 as i32;
                                                self.hyphenator.ligature_present = true;
                                                if self.hyphenator.lig_stack == 0 {
                                                    machine0_at = 4;
                                                    continue 'machine0;
                                                } else {
                                                    machine0_at = 6;
                                                    continue 'machine0;
                                                };
                                            }
                                        };
                                        if self.control.main_j.b2 as i32 > 4 {
                                            if self.control.main_j.b2 as i32 != 7 {
                                                machine0_at = 4;
                                                continue 'machine0;
                                            }
                                        }
                                        if self.hyphenator.cur_l < 256 {
                                            machine0_at = 10;
                                            continue 'machine0;
                                        }
                                        self.control.main_k = self
                                            .fonts
                                            .bchar_label[self.control.main_f.index()];
                                        machine0_at = 11;
                                        continue 'machine0;
                                    }
                                }
                                if self.control.main_j.b0 as i32 == 0 {
                                    self.control.main_k += 1;
                                } else {
                                    if self.control.main_j.b0 as i32 >= 128 {
                                        machine0_at = 4;
                                        continue 'machine0;
                                    }
                                    self.control.main_k = self.control.main_k
                                        + self.control.main_j.b0 as i32 + 1;
                                };
                                machine0_at = 11;
                                continue 'machine0;
                            }
                            _ => {
                                self.control.main_p = self
                                    .memory
                                    .lig_ptr(self.hyphenator.lig_stack);
                                if self.control.main_p > 0 {
                                    self.memory
                                        .set_link(self.modes.tail(), self.control.main_p);
                                    self.modes.set_tail(self.memory.link(self.modes.tail()));
                                }
                                self.memory.temp_ptr = self.hyphenator.lig_stack;
                                self.hyphenator.lig_stack = self
                                    .memory
                                    .link(self.memory.temp_ptr);
                                self.memory
                                    .free_node(self.memory.temp_ptr, SMALL_NODE_SIZE);
                                self.control.main_i = self
                                    .fonts
                                    .font_info[(self
                                        .fonts
                                        .char_base[self.control.main_f.index()]
                                        + self.hyphenator.cur_l) as usize]
                                    .qqqq();
                                self.hyphenator.ligature_present = true;
                                if self.hyphenator.lig_stack == 0 {
                                    if self.control.main_p > 0 {
                                        machine0_at = 8;
                                        continue 'machine0;
                                    } else {
                                        self.hyphenator.cur_r = self.control.bchar;
                                    };
                                } else {
                                    self.hyphenator.cur_r = self
                                        .memory
                                        .subtype(self.hyphenator.lig_stack);
                                };
                                machine0_at = 10;
                                continue 'machine0;
                            }
                        };
                    };
                };
            };
            if self.equivalents.space_skip() == MEM_BOT {
                self.control.main_p = self
                    .fonts
                    .font_glue[self.equivalents.cur_font().index()];
                if self.control.main_p == 0 {
                    self.control.main_p = self.new_spec(Pointer(MEM_BOT))?;
                    self.control.main_k = self
                        .fonts
                        .param_base[self.equivalents.cur_font().index()] + SPACE_CODE;
                    self.memory
                        .set_width(
                            self.control.main_p,
                            Scaled(
                                self.fonts.font_info[self.control.main_k as usize].int(),
                            ),
                        );
                    self.memory
                        .set_stretch(
                            self.control.main_p,
                            Scaled(
                                self
                                    .fonts
                                    .font_info[(self.control.main_k + 1) as usize]
                                    .int(),
                            ),
                        );
                    self.memory
                        .set_shrink(
                            self.control.main_p,
                            Scaled(
                                self
                                    .fonts
                                    .font_info[(self.control.main_k + 2) as usize]
                                    .int(),
                            ),
                        );
                    self.fonts.font_glue[self.equivalents.cur_font().index()] = self
                        .control
                        .main_p;
                }
                self.memory.temp_ptr = self.new_glue(self.control.main_p)?;
            } else {
                self.memory.temp_ptr = self.new_param_glue(SPACE_SKIP_CODE)?;
            };
            self.memory.set_link(self.modes.tail(), self.memory.temp_ptr);
            self.modes.set_tail(self.memory.temp_ptr);
            continue 'l60_loop;
        };
    }
}
