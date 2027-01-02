//! A run of TeX, from its start to its end.
//!
//! Methods of [`Tex`]:
//!
//! - [`close_files_and_terminate`](crate::Tex::close_files_and_terminate): Here we do whatever is needed to complete TeX’s job gracefully on the local operating system.
//! - [`final_cleanup`](crate::Tex::final_cleanup): We get to the `final_cleanup` routine when `\end` or `\dump` has been scanned and `its_all_over`.
//! - [`init_prim`](crate::Tex::init_prim): Initialize all the primitives.
//! - [`main_program`](crate::Tex::main_program): Now this is really it.
//!
//! # The main program
//!
//! Part 51 of the book, §1333 to §1340.
//!
//! ## §1333
//!
//! This is it: the part of TeX that executes all those procedures we have
//! written.
//!
//! Well—almost. Let’s leave space for a few more routines that we may
//! have forgotten.
//!
//! ## §1334
//!
//! We have noted that there are two versions of TeX82. One, called `INITEX`,
//! has to be run first; it initializes everything from scratch, without
//! reading a format file, and it has the capability of dumping a format file.
//! The other one is called ‘`VIRTEX`’; it is a “virgin” program that needs
//! to input a format file in order to get started. `VIRTEX` typically has
//! more memory capacity than `INITEX`, because it does not need the space
//! consumed by the auxiliary hyphenation tables and the numerous calls on
//! [`primitive`], etc.
//!
//! The `VIRTEX` program cannot read a format file instantaneously, of course;
//! the best implementations therefore allow for production versions of TeX that
//! not only avoid the loading routine for Pascal object code, they also have
//! a format file pre-loaded. This is impossible to do if we stick to standard
//! Pascal; but there is a simple way to fool many systems into avoiding the
//! initialization, as follows: (1) We declare a global integer variable
//! called [`ready_already`]. The probability is negligible that this
//! variable holds any particular value like 314159 when `VIRTEX` is first
//! loaded. (2) After we have read in a format file and initialized
//! everything, we set `ready_already:=314159`. (3) Soon `VIRTEX`
//! will print ‘`*`’, waiting for more input; and at this point we
//! interrupt the program and save its core image in some form that the
//! operating system can reload speedily. (4) When that core image is
//! activated, the program starts again at the beginning; but now
//! `ready_already=314159` and all the other global variables have
//! their initial values too. The former chastity has vanished!
//!
//! In other words, if we allow ourselves to test the condition
//! `ready_already=314159`, before [`ready_already`] has been
//! assigned a value, we can avoid the lengthy initialization. Dirty tricks
//! rarely pay off so handsomely.
//!
//! On systems that allow such preloading, the standard program called `TeX`
//! should be the one that has `plain` format preloaded, since that agrees
//! with *The TeXbook*. Other versions, e.g., `AmSTeX`, should also
//! be provided for commonly used formats.
//!
//! ## §1337
//!
//! The present section goes directly to the log file instead of using
//! [`print`] commands, because there’s no need for these strings to take
//! up [`str_pool`] memory when a non-**stat** version of TeX is being used.
//!
//! ## §1340
//!
//! When we begin the following code, TeX’s tables may still contain garbage;
//! the strings might not even be present. Thus we must proceed cautiously to get
//! bootstrapped in.
//!
//! But when we finish this part of the program, TeX is ready to call on the
//! [`main_control`] routine to do its work.
//!
//! # Index
//!
//! Part 55 of the book, §1383.
//!
//! ## §1383
//!
//! Here is where you can find all uses of each identifier in the program,
//! with underlined entries pointing to where the identifier was defined.
//! If the identifier is only one letter long, however, you get to see only
//! the underlined entries. *All references are to section numbers instead of
//! page numbers.*
//!
//! This index also lists error messages and other aspects of the program
//! that you might want to look up some day. For example, the entry
//! for “system dependencies” lists all sections that should receive
//! special attention from people who are installing TeX in a new
//! operating environment. A list of various things that can’t happen appears
//! under “this can’t happen”. Approximately 40 sections are listed under
//! “inner loop”; these account for about 60% of TeX’s running time,
//! exclusive of input and output.
//!
//! [`main_control`]: crate::Tex::main_control
//! [`primitive`]: crate::Tex::primitive
//! [`print`]: crate::print::Printer::print
//! [`ready_already`]: field@crate::job::Job::ready_already
//! [`str_pool`]: field@crate::strings::StringPool::str_pool

use crate::Tex;
use crate::config::*;
use crate::strings::StrNumber;
use crate::print::{NO_PRINT, Selector, TERM_AND_LOG, TERM_ONLY};
use crate::errors::{
    BATCH_MODE, ERROR_STOP_MODE, Exit, FATAL_ERROR_STOP, NONSTOP_MODE, SCROLL_MODE, SPOTLESS,
    WARNING_ISSUED,
};
use crate::memory::Pointer;
use crate::memory::word::{
    MAX_FONT_MAX, MAX_QUARTERWORD, MIN_QUARTERWORD, MemoryWord, WIDE_QUARTERWORD,
};
use crate::memory::nodes::{
    A_LEADERS, C_LEADERS, DEPTH_OFFSET, EXPLICIT, GLUE_NODE, HEIGHT_OFFSET, KERN_NODE, MU_GLUE,
    NORMAL, PENALTY_NODE, WIDTH_OFFSET, X_LEADERS,
};
use crate::commands::*;
use crate::modes::{HMODE, VMODE};
use crate::equivalents::*;
use crate::equivalents::assign::{
    CHAR_DEF_CODE, COUNT_DEF_CODE, DIMEN_DEF_CODE, MATH_CHAR_DEF_CODE, MU_SKIP_DEF_CODE,
    SHOW_BOX_CODE, SHOW_CODE, SHOW_LISTS_CODE, SHOW_THE_CODE, SKIP_DEF_CODE, TOKS_DEF_CODE,
};
use crate::input::{NEW_LINE, ScannerStatus, TOKEN_LIST};
use crate::input::files::{a_close, b_close, w_close};
use crate::input::names::FORMAT_DEFAULT_LENGTH;
use crate::input::expand::{
    BOT_MARK_CODE, FIRST_MARK_CODE, SPLIT_BOT_MARK_CODE, SPLIT_FIRST_MARK_CODE, TOP_MARK_CODE,
};
use crate::input::conditionals::*;
use crate::input::scan::{BADNESS_CODE, DIMEN_VAL, GLUE_VAL, INPUT_LINE_NO_CODE, INT_VAL, MU_VAL};
use crate::input::toks::{
    FONT_NAME_CODE, JOB_NAME_CODE, MEANING_CODE, NUMBER_CODE, ROMAN_NUMERAL_CODE, STRING_CODE,
};
use crate::dvi::{EOP, ID_BYTE, POP, POST, POST_POST};
use crate::dvi::ship::DviIndex;
use crate::build::{
    BOX_CODE, COPY_CODE, FILL_CODE, FIL_CODE, FIL_NEG_CODE, LAST_BOX_CODE, MSKIP_CODE, SKIP_CODE,
    SS_CODE, VSPLIT_CODE, VTOP_CODE,
};
use crate::build::align::{CR_CODE, CR_CR_CODE, SPAN_CODE};
use crate::math::*;
use crate::math::build::{ABOVE_CODE, ATOP_CODE, OVER_CODE};
use crate::extensions::{
    CLOSE_NODE, IMMEDIATE_CODE, OPEN_NODE, SET_LANGUAGE_CODE, SPECIAL_NODE, WRITE_NODE,
};
use pascal_rt::{PascalFile, take, zero};

pub mod format;
pub mod debug;

/// A run of TeX, from its start to its end.
pub struct Job {
    /// Is some “constant” wrong?
    ///
    /// §13
    pub bad: i32,
    /// §1302
    pub format_ident: StrNumber,
    /// For input or output of format information.
    ///
    /// §1308
    pub fmt_file: PascalFile<MemoryWord>,
    /// A sacrifice of purity for economy.
    ///
    /// §1334
    pub ready_already: i32,
}

impl Default for Job {
    fn default() -> Self {
        Job {
            bad: 0,
            format_ident: StrNumber(0),
            fmt_file: zero(),
            ready_already: 0,
        }
    }
}

/// # A run of TeX, from its start to its end
///
/// See [`job`](crate::job).
impl Tex {
    /// Here we do whatever is needed to complete TeX’s job gracefully on the
    /// local operating system. The code here might come into play after a fatal
    /// error; it must therefore consist entirely of “safe” operations that
    /// cannot produce error messages. For example, it would be a mistake to call
    /// `str_room` or [`make_string`] at this time, because a call on [`overflow`]
    /// might lead to an infinite loop.
    /// (Actually there’s one way to get error messages, via [`prepare_mag`];
    /// but that can’t cause infinite recursion.)
    ///
    /// If [`final_cleanup`] is bypassed, this program doesn’t bother to close
    /// the input files that may still be open.
    ///
    /// §1336
    ///
    /// [`final_cleanup`]: crate::Tex::final_cleanup
    /// [`make_string`]: crate::strings::StringPool::make_string
    /// [`overflow`]: crate::Tex::overflow
    /// [`prepare_mag`]: crate::Tex::prepare_mag
    pub fn close_files_and_terminate(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        for i0 in 0..=15 {
            k = i0;
            if self.printer.write_open[k as usize] {
                let mut t1 = take(&mut self.printer.write_file[k as usize]);
                let r2 = a_close(&mut t1);
                self.printer.write_file[k as usize] = t1;
                r2;
            }
        }
        self.equivalents.set_new_line_char(-1);
        if self.equivalents.tracing_stats() > 0 {
            if self.files.log_opened {
                self.printer.log_file.write_char(b' ');
                self.printer.log_file.write_ln();
                self.printer.log_file.write_text(b"Here is how much of TeX's memory");
                self.printer.log_file.write_text(b" you used:");
                self.printer.log_file.write_ln();
                self.printer.log_file.write_char(b' ');
                self.printer
                    .log_file
                    .write_int(self.strings.str_ptr - self.strings.init_str_ptr, 1);
                self.printer.log_file.write_text(b" string");
                if self.strings.str_ptr != self.strings.init_str_ptr + 1 {
                    self.printer.log_file.write_char(b's');
                }
                self.printer.log_file.write_text(b" out of ");
                self.printer
                    .log_file
                    .write_int(MAX_STRINGS - self.strings.init_str_ptr.0, 1);
                self.printer.log_file.write_ln();
                self.printer.log_file.write_char(b' ');
                self.printer
                    .log_file
                    .write_int(self.strings.pool_ptr - self.strings.init_pool_ptr, 1);
                self.printer.log_file.write_text(b" string characters out of ");
                self.printer
                    .log_file
                    .write_int(POOL_SIZE - self.strings.init_pool_ptr.0, 1);
                self.printer.log_file.write_ln();
                self.printer.log_file.write_char(b' ');
                self.printer
                    .log_file
                    .write_int(
                        (self.memory.lo_mem_max - MEM_MIN).0 + self.memory.mem_end.0
                            - self.memory.hi_mem_min.0 + 2,
                        1,
                    );
                self.printer.log_file.write_text(b" words of memory out of ");
                self.printer
                    .log_file
                    .write_int((self.memory.mem_end + 1 - MEM_MIN).0, 1);
                self.printer.log_file.write_ln();
                self.printer.log_file.write_char(b' ');
                self.printer.log_file.write_int(self.equivalents.cs_count, 1);
                self.printer
                    .log_file
                    .write_text(b" multiletter control sequences out of ");
                self.printer.log_file.write_int(HASH_SIZE, 1);
                self.printer.log_file.write_ln();
                self.printer.log_file.write_char(b' ');
                self.printer.log_file.write_int(self.fonts.fmem_ptr, 1);
                self.printer.log_file.write_text(b" words of font info for ");
                self.printer.log_file.write_int(self.fonts.font_ptr.0, 1);
                self.printer.log_file.write_text(b" font");
                if self.fonts.font_ptr != 1 {
                    self.printer.log_file.write_char(b's');
                }
                self.printer.log_file.write_text(b", out of ");
                self.printer.log_file.write_int(FONT_MEM_SIZE, 1);
                self.printer.log_file.write_text(b" for ");
                self.printer.log_file.write_int(FONT_MAX, 1);
                self.printer.log_file.write_ln();
                self.printer.log_file.write_char(b' ');
                self.printer.log_file.write_int(self.patterns.hyph_count, 1);
                self.printer.log_file.write_text(b" hyphenation exception");
                if self.patterns.hyph_count != 1 {
                    self.printer.log_file.write_char(b's');
                }
                self.printer.log_file.write_text(b" out of ");
                self.printer.log_file.write_int(HYPH_SIZE, 1);
                self.printer.log_file.write_ln();
                self.printer.log_file.write_char(b' ');
                self.printer.log_file.write_int(self.input.max_in_stack, 1);
                self.printer.log_file.write_text(b"i,");
                self.printer.log_file.write_int(self.modes.max_nest_stack, 1);
                self.printer.log_file.write_text(b"n,");
                self.printer.log_file.write_int(self.input.max_param_stack, 1);
                self.printer.log_file.write_text(b"p,");
                self.printer.log_file.write_int(self.input.max_buf_stack + 1, 1);
                self.printer.log_file.write_text(b"b,");
                self.printer.log_file.write_int(self.groups.max_save_stack + 6, 1);
                self.printer.log_file.write_text(b"s stack positions out of ");
                self.printer.log_file.write_int(STACK_SIZE, 1);
                self.printer.log_file.write_text(b"i,");
                self.printer.log_file.write_int(NEST_SIZE, 1);
                self.printer.log_file.write_text(b"n,");
                self.printer.log_file.write_int(PARAM_SIZE, 1);
                self.printer.log_file.write_text(b"p,");
                self.printer.log_file.write_int(BUF_SIZE, 1);
                self.printer.log_file.write_text(b"b,");
                self.printer.log_file.write_int(SAVE_SIZE, 1);
                self.printer.log_file.write_char(b's');
                self.printer.log_file.write_ln();
            }
        }
        while self.dvi.cur_s > -1 {
            if self.dvi.cur_s > 0 {
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = POP as u8;
                self.dvi.dvi_ptr += 1;
                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                    self.dvi.dvi_swap();
                }
            } else {
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = EOP as u8;
                self.dvi.dvi_ptr += 1;
                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                    self.dvi.dvi_swap();
                }
                self.dvi.total_pages += 1;
            };
            self.dvi.cur_s -= 1;
        }
        if self.dvi.total_pages == 0 {
            self.printer
                .print_nl(StrNumber(839), &mut self.equivalents, &mut self.strings);
        } else {
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = POST as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_four(self.dvi.last_bop);
            self.dvi.last_bop = (self.dvi.dvi_offset + self.dvi.dvi_ptr - 5).0;
            self.dvi.dvi_four(25400000);
            self.dvi.dvi_four(473628672);
            self.prepare_mag()?;
            self.dvi.dvi_four(self.equivalents.mag());
            self.dvi.dvi_four(self.dvi.max_v.0);
            self.dvi.dvi_four(self.dvi.max_h.0);
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (self.dvi.max_push / 256) as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (self.dvi.max_push % 256) as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (self.dvi.total_pages / 256
                % 256) as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (self.dvi.total_pages % 256)
                as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            while self.fonts.font_ptr > FONT_BASE {
                if self.fonts.font_used[self.fonts.font_ptr.index()] {
                    self.dvi
                        .dvi_font_def(
                            self.fonts.font_ptr,
                            &mut self.fonts,
                            &mut self.strings,
                        );
                }
                self.fonts.font_ptr -= 1;
            }
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = POST_POST as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            self.dvi.dvi_four(self.dvi.last_bop);
            self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = ID_BYTE as u8;
            self.dvi.dvi_ptr += 1;
            if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                self.dvi.dvi_swap();
            }
            k = 4 + (DVI_BUF_SIZE - self.dvi.dvi_ptr.0) % 4;
            while k > 0 {
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = 223;
                self.dvi.dvi_ptr += 1;
                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                    self.dvi.dvi_swap();
                }
                k -= 1;
            }
            if self.dvi.dvi_limit == self.dvi.half_buf {
                self.dvi.write_dvi(self.dvi.half_buf, DviIndex(DVI_BUF_SIZE - 1));
            }
            if self.dvi.dvi_ptr > 0 {
                self.dvi.write_dvi(DviIndex(0), self.dvi.dvi_ptr - 1);
            }
            self.printer
                .print_nl(StrNumber(840), &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_file_name(
                    0,
                    self.files.output_file_name.0,
                    0,
                    &mut self.printer,
                    &mut self.strings,
                );
            self.printer.print(286, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.dvi.total_pages,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(841, &mut self.equivalents, &mut self.strings);
            if self.dvi.total_pages != 1 {
                self.printer.print_char(115, &mut self.equivalents, &mut self.strings);
            }
            self.printer.print(842, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    (self.dvi.dvi_offset + self.dvi.dvi_ptr).0,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(843, &mut self.equivalents, &mut self.strings);
            let mut t3 = take(&mut self.dvi.dvi_file);
            let r4 = b_close(&mut t3);
            self.dvi.dvi_file = t3;
            r4;
        };
        if self.files.log_opened {
            self.printer.log_file.write_ln();
            let mut t5 = take(&mut self.printer.log_file);
            let r6 = a_close(&mut t5);
            self.printer.log_file = t5;
            r6;
            self.printer.selector = Selector(self.printer.selector.0 - 2);
            if self.printer.selector == TERM_ONLY {
                self.printer
                    .print_nl(StrNumber(1277), &mut self.equivalents, &mut self.strings);
                self.equivalents
                    .print_file_name(
                        0,
                        self.files.log_name.0,
                        0,
                        &mut self.printer,
                        &mut self.strings,
                    );
                self.printer.print_char(46, &mut self.equivalents, &mut self.strings);
            }
        }
        Ok(())
    }

    /// We get to the `final_cleanup` routine when `\end` or `\dump` has
    /// been scanned and [`its_all_over`].
    ///
    /// §1338
    ///
    /// [`its_all_over`]: crate::Tex::its_all_over
    pub fn final_cleanup(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        c = self.input.cur_chr;
        if c != 1 {
            self.equivalents.set_new_line_char(-1);
        }
        if self.files.job_name == 0 {
            self.open_log_file()?;
        }
        while self.input.input_ptr > 0 {
            if self.input.state() == TOKEN_LIST {
                self.end_token_list()?;
            } else {
                self.input.end_file_reading();
            };
        }
        while self.input.open_parens > 0 {
            self.printer.print(1278, &mut self.equivalents, &mut self.strings);
            self.input.open_parens -= 1;
        }
        if self.groups.cur_level > LEVEL_ONE {
            self.printer
                .print_nl(StrNumber(40), &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(1279), &mut self.equivalents, &mut self.strings);
            self.printer.print(1280, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.groups.cur_level - LEVEL_ONE,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
        }
        while self.conditionals.cond_ptr != 0 {
            self.printer
                .print_nl(StrNumber(40), &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(1279), &mut self.equivalents, &mut self.strings);
            self.printer.print(1281, &mut self.equivalents, &mut self.strings);
            self.print_cmd_chr(IF_TEST, self.conditionals.cur_if);
            if self.conditionals.if_line != 0 {
                self.printer.print(1282, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.conditionals.if_line,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            self.printer.print(1283, &mut self.equivalents, &mut self.strings);
            self.conditionals.if_line = self
                .memory
                .if_line_field(self.conditionals.cond_ptr);
            self.conditionals.cur_if = self.memory.subtype(self.conditionals.cond_ptr);
            self.memory.temp_ptr = self.conditionals.cond_ptr;
            self.conditionals.cond_ptr = self.memory.link(self.conditionals.cond_ptr);
            self.memory.free_node(self.memory.temp_ptr, IF_NODE_SIZE);
        }
        if self.errors.history != SPOTLESS {
            if self.errors.history == WARNING_ISSUED
                || self.errors.interaction < ERROR_STOP_MODE
            {
                if self.printer.selector == TERM_AND_LOG {
                    self.printer.selector = TERM_ONLY;
                    self.printer
                        .print_nl(
                            StrNumber(1284),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.selector = TERM_AND_LOG;
                }
            }
        }
        if c == 1 {
            for i0 in TOP_MARK_CODE..=SPLIT_BOT_MARK_CODE {
                c = i0;
                if self.expansion.cur_mark[c as usize] != 0 {
                    self.memory.delete_token_ref(self.expansion.cur_mark[c as usize]);
                }
            }
            if self.page.last_glue != 268435455 {
                self.memory.delete_glue_ref(self.page.last_glue);
            }
            self.store_fmt_file()?;
            return Ok(());
            self.printer
                .print_nl(StrNumber(1285), &mut self.equivalents, &mut self.strings);
            return Ok(());
        }
        Ok(())
    }

    /// Initialize all the primitives.
    ///
    /// §1339
    pub fn init_prim(&mut self) -> Result<(), Exit> {
        self.equivalents.no_new_control_sequence = false;
        self.primitive(StrNumber(375), ASSIGN_GLUE, 624526)?;
        self.primitive(StrNumber(376), ASSIGN_GLUE, 624527)?;
        self.primitive(StrNumber(377), ASSIGN_GLUE, 624528)?;
        self.primitive(StrNumber(378), ASSIGN_GLUE, 624529)?;
        self.primitive(StrNumber(379), ASSIGN_GLUE, 624530)?;
        self.primitive(StrNumber(380), ASSIGN_GLUE, 624531)?;
        self.primitive(StrNumber(381), ASSIGN_GLUE, 624532)?;
        self.primitive(StrNumber(382), ASSIGN_GLUE, 624533)?;
        self.primitive(StrNumber(383), ASSIGN_GLUE, 624534)?;
        self.primitive(StrNumber(384), ASSIGN_GLUE, 624535)?;
        self.primitive(StrNumber(385), ASSIGN_GLUE, 624536)?;
        self.primitive(StrNumber(386), ASSIGN_GLUE, 624537)?;
        self.primitive(StrNumber(387), ASSIGN_GLUE, 624538)?;
        self.primitive(StrNumber(388), ASSIGN_GLUE, 624539)?;
        self.primitive(StrNumber(389), ASSIGN_GLUE, 624540)?;
        self.primitive(StrNumber(390), ASSIGN_MU_GLUE, 624541)?;
        self.primitive(StrNumber(391), ASSIGN_MU_GLUE, 624542)?;
        self.primitive(StrNumber(392), ASSIGN_MU_GLUE, 624543)?;
        self.primitive(StrNumber(397), ASSIGN_TOKS, OUTPUT_ROUTINE_LOC)?;
        self.primitive(StrNumber(398), ASSIGN_TOKS, EVERY_PAR_LOC)?;
        self.primitive(StrNumber(399), ASSIGN_TOKS, EVERY_MATH_LOC)?;
        self.primitive(StrNumber(400), ASSIGN_TOKS, EVERY_DISPLAY_LOC)?;
        self.primitive(StrNumber(401), ASSIGN_TOKS, EVERY_HBOX_LOC)?;
        self.primitive(StrNumber(402), ASSIGN_TOKS, EVERY_VBOX_LOC)?;
        self.primitive(StrNumber(403), ASSIGN_TOKS, EVERY_JOB_LOC)?;
        self.primitive(StrNumber(404), ASSIGN_TOKS, EVERY_CR_LOC)?;
        self.primitive(StrNumber(405), ASSIGN_TOKS, ERR_HELP_LOC)?;
        self.primitive(StrNumber(419), ASSIGN_INT, 626907)?;
        self.primitive(StrNumber(420), ASSIGN_INT, 626908)?;
        self.primitive(StrNumber(421), ASSIGN_INT, 626909)?;
        self.primitive(StrNumber(422), ASSIGN_INT, 626910)?;
        self.primitive(StrNumber(423), ASSIGN_INT, 626911)?;
        self.primitive(StrNumber(424), ASSIGN_INT, 626912)?;
        self.primitive(StrNumber(425), ASSIGN_INT, 626913)?;
        self.primitive(StrNumber(426), ASSIGN_INT, 626914)?;
        self.primitive(StrNumber(427), ASSIGN_INT, 626915)?;
        self.primitive(StrNumber(428), ASSIGN_INT, 626916)?;
        self.primitive(StrNumber(429), ASSIGN_INT, 626917)?;
        self.primitive(StrNumber(430), ASSIGN_INT, 626918)?;
        self.primitive(StrNumber(431), ASSIGN_INT, 626919)?;
        self.primitive(StrNumber(432), ASSIGN_INT, 626920)?;
        self.primitive(StrNumber(433), ASSIGN_INT, 626921)?;
        self.primitive(StrNumber(434), ASSIGN_INT, 626922)?;
        self.primitive(StrNumber(435), ASSIGN_INT, 626923)?;
        self.primitive(StrNumber(436), ASSIGN_INT, 626924)?;
        self.primitive(StrNumber(437), ASSIGN_INT, 626925)?;
        self.primitive(StrNumber(438), ASSIGN_INT, 626926)?;
        self.primitive(StrNumber(439), ASSIGN_INT, 626927)?;
        self.primitive(StrNumber(440), ASSIGN_INT, 626928)?;
        self.primitive(StrNumber(441), ASSIGN_INT, 626929)?;
        self.primitive(StrNumber(442), ASSIGN_INT, 626930)?;
        self.primitive(StrNumber(443), ASSIGN_INT, 626931)?;
        self.primitive(StrNumber(444), ASSIGN_INT, 626932)?;
        self.primitive(StrNumber(445), ASSIGN_INT, 626933)?;
        self.primitive(StrNumber(446), ASSIGN_INT, 626934)?;
        self.primitive(StrNumber(447), ASSIGN_INT, 626935)?;
        self.primitive(StrNumber(448), ASSIGN_INT, 626936)?;
        self.primitive(StrNumber(449), ASSIGN_INT, 626937)?;
        self.primitive(StrNumber(450), ASSIGN_INT, 626938)?;
        self.primitive(StrNumber(451), ASSIGN_INT, 626939)?;
        self.primitive(StrNumber(452), ASSIGN_INT, 626940)?;
        self.primitive(StrNumber(453), ASSIGN_INT, 626941)?;
        self.primitive(StrNumber(454), ASSIGN_INT, 626942)?;
        self.primitive(StrNumber(455), ASSIGN_INT, 626943)?;
        self.primitive(StrNumber(456), ASSIGN_INT, 626944)?;
        self.primitive(StrNumber(457), ASSIGN_INT, 626945)?;
        self.primitive(StrNumber(458), ASSIGN_INT, 626946)?;
        self.primitive(StrNumber(459), ASSIGN_INT, 626947)?;
        self.primitive(StrNumber(460), ASSIGN_INT, 626948)?;
        self.primitive(StrNumber(461), ASSIGN_INT, 626949)?;
        self.primitive(StrNumber(462), ASSIGN_INT, 626950)?;
        self.primitive(StrNumber(463), ASSIGN_INT, 626951)?;
        self.primitive(StrNumber(464), ASSIGN_INT, 626952)?;
        self.primitive(StrNumber(465), ASSIGN_INT, 626953)?;
        self.primitive(StrNumber(466), ASSIGN_INT, 626954)?;
        self.primitive(StrNumber(467), ASSIGN_INT, 626955)?;
        self.primitive(StrNumber(468), ASSIGN_INT, 626956)?;
        self.primitive(StrNumber(469), ASSIGN_INT, 626957)?;
        self.primitive(StrNumber(470), ASSIGN_INT, 626958)?;
        self.primitive(StrNumber(471), ASSIGN_INT, 626959)?;
        self.primitive(StrNumber(472), ASSIGN_INT, 626960)?;
        self.primitive(StrNumber(473), ASSIGN_INT, 626961)?;
        self.primitive(StrNumber(477), ASSIGN_DIMEN, 627474)?;
        self.primitive(StrNumber(478), ASSIGN_DIMEN, 627475)?;
        self.primitive(StrNumber(479), ASSIGN_DIMEN, 627476)?;
        self.primitive(StrNumber(480), ASSIGN_DIMEN, 627477)?;
        self.primitive(StrNumber(481), ASSIGN_DIMEN, 627478)?;
        self.primitive(StrNumber(482), ASSIGN_DIMEN, 627479)?;
        self.primitive(StrNumber(483), ASSIGN_DIMEN, 627480)?;
        self.primitive(StrNumber(484), ASSIGN_DIMEN, 627481)?;
        self.primitive(StrNumber(485), ASSIGN_DIMEN, 627482)?;
        self.primitive(StrNumber(486), ASSIGN_DIMEN, 627483)?;
        self.primitive(StrNumber(487), ASSIGN_DIMEN, 627484)?;
        self.primitive(StrNumber(488), ASSIGN_DIMEN, 627485)?;
        self.primitive(StrNumber(489), ASSIGN_DIMEN, 627486)?;
        self.primitive(StrNumber(490), ASSIGN_DIMEN, 627487)?;
        self.primitive(StrNumber(491), ASSIGN_DIMEN, 627488)?;
        self.primitive(StrNumber(492), ASSIGN_DIMEN, 627489)?;
        self.primitive(StrNumber(493), ASSIGN_DIMEN, 627490)?;
        self.primitive(StrNumber(494), ASSIGN_DIMEN, 627491)?;
        self.primitive(StrNumber(495), ASSIGN_DIMEN, 627492)?;
        self.primitive(StrNumber(496), ASSIGN_DIMEN, 627493)?;
        self.primitive(StrNumber(497), ASSIGN_DIMEN, 627494)?;
        self.primitive(StrNumber(32), EX_SPACE, 0)?;
        self.primitive(StrNumber(47), ITAL_CORR, 0)?;
        self.primitive(StrNumber(507), ACCENT, 0)?;
        self.primitive(StrNumber(508), ADVANCE, 0)?;
        self.primitive(StrNumber(509), AFTER_ASSIGNMENT, 0)?;
        self.primitive(StrNumber(510), AFTER_GROUP, 0)?;
        self.primitive(StrNumber(511), BEGIN_GROUP, 0)?;
        self.primitive(StrNumber(512), CHAR_NUM, 0)?;
        self.primitive(StrNumber(503), CS_NAME, 0)?;
        self.primitive(StrNumber(513), DELIM_NUM, 0)?;
        self.primitive(StrNumber(514), DIVIDE, 0)?;
        self.primitive(StrNumber(504), END_CS_NAME, 0)?;
        self.primitive(StrNumber(515), END_GROUP, 0)?;
        self.equivalents.set_text(FROZEN_END_GROUP, StrNumber(515));
        self.equivalents.eqtb[615515] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(516), EXPAND_AFTER, 0)?;
        self.primitive(StrNumber(517), DEF_FONT, 0)?;
        self.primitive(StrNumber(518), ASSIGN_FONT_DIMEN, 0)?;
        self.primitive(StrNumber(519), HALIGN, 0)?;
        self.primitive(StrNumber(520), HRULE, 0)?;
        self.primitive(StrNumber(521), IGNORE_SPACES, 0)?;
        self.primitive(StrNumber(329), INSERT, 0)?;
        self.primitive(StrNumber(350), MARK, 0)?;
        self.primitive(StrNumber(522), MATH_ACCENT, 0)?;
        self.primitive(StrNumber(523), MATH_CHAR_NUM, 0)?;
        self.primitive(StrNumber(524), MATH_CHOICE, 0)?;
        self.primitive(StrNumber(525), CurCmd(MULTIPLY), 0)?;
        self.primitive(StrNumber(526), NO_ALIGN, 0)?;
        self.primitive(StrNumber(527), NO_BOUNDARY, 0)?;
        self.primitive(StrNumber(528), NO_EXPAND, 0)?;
        self.primitive(StrNumber(334), NON_SCRIPT, 0)?;
        self.primitive(StrNumber(529), OMIT, 0)?;
        self.primitive(StrNumber(407), SET_SHAPE, 0)?;
        self.primitive(StrNumber(530), BREAK_PENALTY, 0)?;
        self.primitive(StrNumber(531), SET_PREV_GRAF, 0)?;
        self.primitive(StrNumber(532), RADICAL, 0)?;
        self.primitive(StrNumber(533), READ_TO_CS, 0)?;
        self.primitive(StrNumber(534), RELAX, 256)?;
        self.equivalents.set_text(FROZEN_RELAX, StrNumber(534));
        self.equivalents.eqtb[615520] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(535), SET_BOX, 0)?;
        self.primitive(StrNumber(536), THE, 0)?;
        self.primitive(StrNumber(406), TOKS_REGISTER, 0)?;
        self.primitive(StrNumber(351), VADJUST, 0)?;
        self.primitive(StrNumber(537), VALIGN, 0)?;
        self.primitive(StrNumber(538), VCENTER, 0)?;
        self.primitive(StrNumber(539), VRULE, 0)?;
        self.primitive(StrNumber(596), PAR_END, 256)?;
        self.input.par_loc = Pointer(self.scanner.cur_val);
        self.input.par_token = (4095 + self.input.par_loc).0;
        self.primitive(StrNumber(628), INPUT, 0)?;
        self.primitive(StrNumber(629), INPUT, 1)?;
        self.primitive(StrNumber(630), TOP_BOT_MARK, TOP_MARK_CODE)?;
        self.primitive(StrNumber(631), TOP_BOT_MARK, FIRST_MARK_CODE)?;
        self.primitive(StrNumber(632), TOP_BOT_MARK, BOT_MARK_CODE)?;
        self.primitive(StrNumber(633), TOP_BOT_MARK, SPLIT_FIRST_MARK_CODE)?;
        self.primitive(StrNumber(634), TOP_BOT_MARK, SPLIT_BOT_MARK_CODE)?;
        self.primitive(StrNumber(475), REGISTER, INT_VAL.0)?;
        self.primitive(StrNumber(499), REGISTER, DIMEN_VAL.0)?;
        self.primitive(StrNumber(394), REGISTER, GLUE_VAL.0)?;
        self.primitive(StrNumber(395), REGISTER, MU_VAL.0)?;
        self.primitive(StrNumber(667), SET_AUX, HMODE)?;
        self.primitive(StrNumber(668), SET_AUX, VMODE)?;
        self.primitive(StrNumber(669), SET_PAGE_INT, 0)?;
        self.primitive(StrNumber(670), SET_PAGE_INT, 1)?;
        self.primitive(StrNumber(671), SET_BOX_DIMEN, WIDTH_OFFSET)?;
        self.primitive(StrNumber(672), SET_BOX_DIMEN, HEIGHT_OFFSET)?;
        self.primitive(StrNumber(673), SET_BOX_DIMEN, DEPTH_OFFSET)?;
        self.primitive(StrNumber(674), LAST_ITEM, INT_VAL.0)?;
        self.primitive(StrNumber(675), LAST_ITEM, DIMEN_VAL.0)?;
        self.primitive(StrNumber(676), LAST_ITEM, GLUE_VAL.0)?;
        self.primitive(StrNumber(677), LAST_ITEM, INPUT_LINE_NO_CODE)?;
        self.primitive(StrNumber(678), LAST_ITEM, BADNESS_CODE)?;
        self.primitive(StrNumber(734), CONVERT, NUMBER_CODE)?;
        self.primitive(StrNumber(735), CONVERT, ROMAN_NUMERAL_CODE)?;
        self.primitive(StrNumber(736), CONVERT, STRING_CODE)?;
        self.primitive(StrNumber(737), CONVERT, MEANING_CODE)?;
        self.primitive(StrNumber(738), CONVERT, FONT_NAME_CODE)?;
        self.primitive(StrNumber(739), CONVERT, JOB_NAME_CODE)?;
        self.primitive(StrNumber(756), IF_TEST, IF_CHAR_CODE)?;
        self.primitive(StrNumber(757), IF_TEST, IF_CAT_CODE)?;
        self.primitive(StrNumber(758), IF_TEST, IF_INT_CODE)?;
        self.primitive(StrNumber(759), IF_TEST, IF_DIM_CODE)?;
        self.primitive(StrNumber(760), IF_TEST, IF_ODD_CODE)?;
        self.primitive(StrNumber(761), IF_TEST, IF_VMODE_CODE)?;
        self.primitive(StrNumber(762), IF_TEST, IF_HMODE_CODE)?;
        self.primitive(StrNumber(763), IF_TEST, IF_MMODE_CODE)?;
        self.primitive(StrNumber(764), IF_TEST, IF_INNER_CODE)?;
        self.primitive(StrNumber(765), IF_TEST, IF_VOID_CODE)?;
        self.primitive(StrNumber(766), IF_TEST, IF_HBOX_CODE)?;
        self.primitive(StrNumber(767), IF_TEST, IF_VBOX_CODE)?;
        self.primitive(StrNumber(768), IF_TEST, IFX_CODE)?;
        self.primitive(StrNumber(769), IF_TEST, IF_EOF_CODE)?;
        self.primitive(StrNumber(770), IF_TEST, IF_TRUE_CODE)?;
        self.primitive(StrNumber(771), IF_TEST, IF_FALSE_CODE)?;
        self.primitive(StrNumber(772), IF_TEST, IF_CASE_CODE)?;
        self.primitive(StrNumber(773), FI_OR_ELSE, FI_CODE)?;
        self.equivalents.set_text(FROZEN_FI, StrNumber(773));
        self.equivalents.eqtb[615517] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(774), FI_OR_ELSE, OR_CODE)?;
        self.primitive(StrNumber(775), FI_OR_ELSE, ELSE_CODE)?;
        self.primitive(StrNumber(803), SET_FONT, FONT_BASE)?;
        self.equivalents.set_text(FROZEN_NULL_FONT, StrNumber(803));
        self.equivalents.eqtb[615523] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(900), TAB_MARK, SPAN_CODE)?;
        self.primitive(StrNumber(901), CAR_RET, CR_CODE)?;
        self.equivalents.set_text(FROZEN_CR, StrNumber(901));
        self.equivalents.eqtb[615514] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(902), CAR_RET, CR_CR_CODE)?;
        self.equivalents.set_text(FROZEN_END_TEMPLATE, StrNumber(903));
        self.equivalents.set_text(FROZEN_ENDV, StrNumber(903));
        self.equivalents.set_eq_type(FROZEN_ENDV, ENDV);
        self.equivalents.set_equiv(FROZEN_ENDV, 4999988);
        self.equivalents.set_eq_level(FROZEN_ENDV, LEVEL_ONE);
        self.equivalents.eqtb[615518] = self.equivalents.eqtb[615519];
        self.equivalents.set_eq_type(FROZEN_END_TEMPLATE, END_TEMPLATE);
        self.primitive(StrNumber(972), SET_PAGE_DIMEN, 0)?;
        self.primitive(StrNumber(973), SET_PAGE_DIMEN, 1)?;
        self.primitive(StrNumber(974), SET_PAGE_DIMEN, 2)?;
        self.primitive(StrNumber(975), SET_PAGE_DIMEN, 3)?;
        self.primitive(StrNumber(976), SET_PAGE_DIMEN, 4)?;
        self.primitive(StrNumber(977), SET_PAGE_DIMEN, 5)?;
        self.primitive(StrNumber(978), SET_PAGE_DIMEN, 6)?;
        self.primitive(StrNumber(979), SET_PAGE_DIMEN, 7)?;
        self.primitive(StrNumber(1027), STOP, 0)?;
        self.primitive(StrNumber(1028), STOP, 1)?;
        self.primitive(StrNumber(1029), HSKIP, SKIP_CODE)?;
        self.primitive(StrNumber(1030), HSKIP, FIL_CODE)?;
        self.primitive(StrNumber(1031), HSKIP, FILL_CODE)?;
        self.primitive(StrNumber(1032), HSKIP, SS_CODE)?;
        self.primitive(StrNumber(1033), HSKIP, FIL_NEG_CODE)?;
        self.primitive(StrNumber(1034), VSKIP, SKIP_CODE)?;
        self.primitive(StrNumber(1035), VSKIP, FIL_CODE)?;
        self.primitive(StrNumber(1036), VSKIP, FILL_CODE)?;
        self.primitive(StrNumber(1037), VSKIP, SS_CODE)?;
        self.primitive(StrNumber(1038), VSKIP, FIL_NEG_CODE)?;
        self.primitive(StrNumber(335), MSKIP, MSKIP_CODE)?;
        self.primitive(StrNumber(339), KERN, EXPLICIT)?;
        self.primitive(StrNumber(341), MKERN, MU_GLUE)?;
        self.primitive(StrNumber(1056), HMOVE, 1)?;
        self.primitive(StrNumber(1057), HMOVE, 0)?;
        self.primitive(StrNumber(1058), VMOVE, 1)?;
        self.primitive(StrNumber(1059), VMOVE, 0)?;
        self.primitive(StrNumber(408), MAKE_BOX, BOX_CODE)?;
        self.primitive(StrNumber(1060), MAKE_BOX, COPY_CODE)?;
        self.primitive(StrNumber(1061), MAKE_BOX, LAST_BOX_CODE)?;
        self.primitive(StrNumber(967), MAKE_BOX, VSPLIT_CODE)?;
        self.primitive(StrNumber(1062), MAKE_BOX, VTOP_CODE)?;
        self.primitive(StrNumber(969), MAKE_BOX, 5)?;
        self.primitive(StrNumber(1063), MAKE_BOX, 106)?;
        self.primitive(StrNumber(1064), LEADER_SHIP, 99)?;
        self.primitive(StrNumber(1065), LEADER_SHIP, A_LEADERS)?;
        self.primitive(StrNumber(1066), LEADER_SHIP, C_LEADERS)?;
        self.primitive(StrNumber(1067), LEADER_SHIP, X_LEADERS)?;
        self.primitive(StrNumber(1082), START_PAR, 1)?;
        self.primitive(StrNumber(1083), START_PAR, 0)?;
        self.primitive(StrNumber(1092), REMOVE_ITEM, PENALTY_NODE.0)?;
        self.primitive(StrNumber(1093), REMOVE_ITEM, KERN_NODE.0)?;
        self.primitive(StrNumber(1094), REMOVE_ITEM, GLUE_NODE.0)?;
        self.primitive(StrNumber(1095), UN_HBOX, BOX_CODE)?;
        self.primitive(StrNumber(1096), UN_HBOX, COPY_CODE)?;
        self.primitive(StrNumber(1097), UN_VBOX, BOX_CODE)?;
        self.primitive(StrNumber(1098), UN_VBOX, COPY_CODE)?;
        self.primitive(StrNumber(45), DISCRETIONARY, 1)?;
        self.primitive(StrNumber(348), DISCRETIONARY, 0)?;
        self.primitive(StrNumber(1129), EQ_NO, 0)?;
        self.primitive(StrNumber(1130), EQ_NO, 1)?;
        self.primitive(StrNumber(868), MATH_COMP, ORD_NOAD.0)?;
        self.primitive(StrNumber(869), MATH_COMP, OP_NOAD.0)?;
        self.primitive(StrNumber(870), MATH_COMP, BIN_NOAD.0)?;
        self.primitive(StrNumber(871), MATH_COMP, REL_NOAD.0)?;
        self.primitive(StrNumber(872), MATH_COMP, OPEN_NOAD.0)?;
        self.primitive(StrNumber(873), MATH_COMP, CLOSE_NOAD.0)?;
        self.primitive(StrNumber(874), MATH_COMP, PUNCT_NOAD.0)?;
        self.primitive(StrNumber(875), MATH_COMP, INNER_NOAD.0)?;
        self.primitive(StrNumber(877), MATH_COMP, UNDER_NOAD.0)?;
        self.primitive(StrNumber(876), MATH_COMP, OVER_NOAD.0)?;
        self.primitive(StrNumber(1131), LIMIT_SWITCH, NORMAL)?;
        self.primitive(StrNumber(880), LIMIT_SWITCH, LIMITS)?;
        self.primitive(StrNumber(881), LIMIT_SWITCH, NO_LIMITS)?;
        self.primitive(StrNumber(863), MATH_STYLE, DISPLAY_STYLE)?;
        self.primitive(StrNumber(864), MATH_STYLE, TEXT_STYLE.0)?;
        self.primitive(StrNumber(865), MATH_STYLE, SCRIPT_STYLE.0)?;
        self.primitive(StrNumber(866), MATH_STYLE, SCRIPT_SCRIPT_STYLE)?;
        self.primitive(StrNumber(1149), ABOVE, ABOVE_CODE)?;
        self.primitive(StrNumber(1150), ABOVE, OVER_CODE)?;
        self.primitive(StrNumber(1151), ABOVE, ATOP_CODE)?;
        self.primitive(StrNumber(1152), ABOVE, 3)?;
        self.primitive(StrNumber(1153), ABOVE, 4)?;
        self.primitive(StrNumber(1154), ABOVE, 5)?;
        self.primitive(StrNumber(878), LEFT_RIGHT, LEFT_NOAD.0)?;
        self.primitive(StrNumber(879), LEFT_RIGHT, RIGHT_NOAD.0)?;
        self.equivalents.set_text(FROZEN_RIGHT, StrNumber(879));
        self.equivalents.eqtb[615516] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(1173), PREFIX, 1)?;
        self.primitive(StrNumber(1174), PREFIX, 2)?;
        self.primitive(StrNumber(1175), PREFIX, 4)?;
        self.primitive(StrNumber(1176), DEF, 0)?;
        self.primitive(StrNumber(1177), DEF, 1)?;
        self.primitive(StrNumber(1178), DEF, 2)?;
        self.primitive(StrNumber(1179), DEF, 3)?;
        self.primitive(StrNumber(1193), LET, NORMAL)?;
        self.primitive(StrNumber(1194), LET, 1)?;
        self.primitive(StrNumber(1195), SHORTHAND_DEF, CHAR_DEF_CODE)?;
        self.primitive(StrNumber(1196), SHORTHAND_DEF, MATH_CHAR_DEF_CODE)?;
        self.primitive(StrNumber(1197), SHORTHAND_DEF, COUNT_DEF_CODE)?;
        self.primitive(StrNumber(1198), SHORTHAND_DEF, DIMEN_DEF_CODE)?;
        self.primitive(StrNumber(1199), SHORTHAND_DEF, SKIP_DEF_CODE)?;
        self.primitive(StrNumber(1200), SHORTHAND_DEF, MU_SKIP_DEF_CODE)?;
        self.primitive(StrNumber(1201), SHORTHAND_DEF, TOKS_DEF_CODE)?;
        self.primitive(StrNumber(414), DEF_CODE, CAT_CODE_BASE)?;
        self.primitive(StrNumber(418), DEF_CODE, MATH_CODE_BASE)?;
        self.primitive(StrNumber(415), DEF_CODE, LC_CODE_BASE)?;
        self.primitive(StrNumber(416), DEF_CODE, UC_CODE_BASE)?;
        self.primitive(StrNumber(417), DEF_CODE, SF_CODE_BASE)?;
        self.primitive(StrNumber(476), DEF_CODE, DEL_CODE_BASE)?;
        self.primitive(StrNumber(411), DEF_FAMILY, MATH_FONT_BASE)?;
        self.primitive(StrNumber(412), DEF_FAMILY, 625595)?;
        self.primitive(StrNumber(413), DEF_FAMILY, 625611)?;
        self.primitive(StrNumber(943), HYPH_DATA, 0)?;
        self.primitive(StrNumber(955), HYPH_DATA, 1)?;
        self.primitive(StrNumber(1219), ASSIGN_FONT_INT, 0)?;
        self.primitive(StrNumber(1220), ASSIGN_FONT_INT, 1)?;
        self.primitive(StrNumber(274), SET_INTERACTION, BATCH_MODE.0)?;
        self.primitive(StrNumber(275), SET_INTERACTION, NONSTOP_MODE.0)?;
        self.primitive(StrNumber(276), SET_INTERACTION, SCROLL_MODE.0)?;
        self.primitive(StrNumber(1229), SET_INTERACTION, ERROR_STOP_MODE.0)?;
        self.primitive(StrNumber(1230), IN_STREAM, 1)?;
        self.primitive(StrNumber(1231), IN_STREAM, 0)?;
        self.primitive(StrNumber(1232), MESSAGE, 0)?;
        self.primitive(StrNumber(1233), MESSAGE, 1)?;
        self.primitive(StrNumber(1239), CASE_SHIFT, LC_CODE_BASE)?;
        self.primitive(StrNumber(1240), CASE_SHIFT, UC_CODE_BASE)?;
        self.primitive(StrNumber(1241), XRAY, SHOW_CODE)?;
        self.primitive(StrNumber(1242), XRAY, SHOW_BOX_CODE)?;
        self.primitive(StrNumber(1243), XRAY, SHOW_THE_CODE)?;
        self.primitive(StrNumber(1244), XRAY, SHOW_LISTS_CODE)?;
        self.primitive(StrNumber(1287), EXTENSION, OPEN_NODE)?;
        self.primitive(StrNumber(593), EXTENSION, WRITE_NODE)?;
        self.printer.write_loc = Pointer(self.scanner.cur_val);
        self.primitive(StrNumber(1288), EXTENSION, CLOSE_NODE)?;
        self.primitive(StrNumber(1289), EXTENSION, SPECIAL_NODE)?;
        self.primitive(StrNumber(1290), EXTENSION, IMMEDIATE_CODE)?;
        self.primitive(StrNumber(1291), EXTENSION, SET_LANGUAGE_CODE)?;
        self.equivalents.no_new_control_sequence = true;
        Ok(())
    }

    /// Now this is really it: TeX starts and ends here.
    ///
    /// The initial test involving [`ready_already`] should be deleted if the
    /// Pascal runtime system is smart enough to detect such a “mistake.”
    ///
    /// §1335
    ///
    /// [`ready_already`]: field@crate::job::Job::ready_already
    pub fn main_program(&mut self, mut state: usize) -> Result<(), Exit> {
        'machine0: loop {
            match state {
                0 => {
                    self.errors.history = FATAL_ERROR_STOP;
                    self.printer.term_out.rewrite(b"TTY:");
                    if self.job.ready_already == 314159 {
                        state = 1;
                        continue 'machine0;
                    }
                    self.job.bad = 0;
                    if HALF_ERROR_LINE < 30 || HALF_ERROR_LINE > ERROR_LINE - 15 {
                        self.job.bad = 1;
                    }
                    if MAX_PRINT_LINE < 60 {
                        self.job.bad = 2;
                    }
                    if DVI_BUF_SIZE % 8 != 0 {
                        self.job.bad = 3;
                    }
                    if 1100 > 4999999 {
                        self.job.bad = 4;
                    }
                    if HASH_PRIME > HASH_SIZE {
                        self.job.bad = 5;
                    }
                    if MAX_IN_OPEN >= 128 {
                        self.job.bad = 6;
                    }
                    if 4999999 < 267 {
                        self.job.bad = 7;
                    }
                    if MEM_MIN != MEM_BOT || MEM_MAX != 4999999 {
                        self.job.bad = 10;
                    }
                    if MEM_MIN > MEM_BOT || MEM_MAX < 4999999 {
                        self.job.bad = 10;
                    }
                    if MIN_QUARTERWORD > 0 || MAX_QUARTERWORD < 127 {
                        self.job.bad = 11;
                    }
                    if 0 > 0 || 268435455 < 32767 {
                        self.job.bad = 12;
                    }
                    if MIN_QUARTERWORD < 0 || MAX_QUARTERWORD > 268435455 {
                        self.job.bad = 13;
                    }
                    if MEM_MIN < 0 || MEM_MAX >= 268435455
                        || MEM_BOT - MEM_MIN > 268435456
                    {
                        self.job.bad = 14;
                    }
                    if FONT_BASE < MIN_QUARTERWORD || MAX_FONT_MAX > WIDE_QUARTERWORD {
                        self.job.bad = 15;
                    }
                    if FONT_MAX > 9000 {
                        self.job.bad = 16;
                    }
                    if SAVE_SIZE > 268435455 || MAX_STRINGS > 268435455 {
                        self.job.bad = 17;
                    }
                    if BUF_SIZE > 268435455 {
                        self.job.bad = 18;
                    }
                    if 255 < 255 {
                        self.job.bad = 19;
                    }
                    if 628620 > 268435455 {
                        self.job.bad = 21;
                    }
                    if FORMAT_DEFAULT_LENGTH > FILE_NAME_SIZE {
                        self.job.bad = 31;
                    }
                    if 536870910 < 4999999 - MEM_MIN {
                        self.job.bad = 41;
                    }
                    if self.job.bad > 0 {
                        self.printer
                            .term_out
                            .write_text(
                                b"Ouch---my internal constants have been clobbered!",
                            );
                        self.printer.term_out.write_text(b"---case ");
                        self.printer.term_out.write_int(self.job.bad, 1);
                        self.printer.term_out.write_ln();
                        state = 3;
                        continue 'machine0;
                    }
                    self.initialize();
                    if !self
                        .strings
                        .get_strings_started(&mut self.files, &mut self.printer)?
                    {
                        state = 3;
                        continue 'machine0;
                    }
                    self.init_prim()?;
                    self.strings.init_str_ptr = self.strings.str_ptr;
                    self.strings.init_pool_ptr = self.strings.pool_ptr;
                    self.fix_date_and_time();
                    self.job.ready_already = 314159;
                    state = 1;
                }
                1 => {
                    self.printer.selector = TERM_ONLY;
                    self.printer.tally = 0;
                    self.printer.term_offset = 0;
                    self.printer.file_offset = 0;
                    self.printer
                        .term_out
                        .write_text(b"This is TeX, Version 3.141592653");
                    if self.job.format_ident == 0 {
                        self.printer.term_out.write_text(b" (no format preloaded)");
                        self.printer.term_out.write_ln();
                    } else {
                        self.printer
                            .slow_print(
                                self.job.format_ident.0,
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer.print_ln();
                    };
                    self.printer.term_out.flush();
                    self.files.job_name = StrNumber(0);
                    self.files.name_in_progress = false;
                    self.files.log_opened = false;
                    self.files.output_file_name = StrNumber(0);
                    self.input.input_ptr = 0;
                    self.input.max_in_stack = 0;
                    self.input.in_open = 0;
                    self.input.open_parens = 0;
                    self.input.max_buf_stack = 0;
                    self.input.param_ptr = 0;
                    self.input.max_param_stack = 0;
                    self.input.first = BUF_SIZE;
                    loop {
                        self.input.buffer[self.input.first as usize] = 0;
                        self.input.first -= 1;
                        if self.input.first == 0 {
                            break;
                        }
                    };
                    self.input.scanner_status = ScannerStatus(NORMAL);
                    self.input.warning_index = Pointer(0);
                    self.input.first = 1;
                    self.input.set_state(NEW_LINE);
                    self.input.set_start(1);
                    self.input.set_index(0);
                    self.input.line = 0;
                    self.input.set_name(0);
                    self.input.force_eof = false;
                    self.input.align_state = 1000000;
                    if !self.init_terminal()? {
                        state = 3;
                        continue 'machine0;
                    }
                    self.input.set_limit(self.input.last);
                    self.input.first = self.input.last + 1;
                    if self.job.format_ident == 0
                        || self.input.buffer[self.input.loc() as usize] as i32 == 38
                    {
                        if self.job.format_ident != 0 {
                            self.initialize();
                        }
                        if !self.open_fmt_file() {
                            state = 3;
                            continue 'machine0;
                        }
                        if !self.load_fmt_file() {
                            let mut t1 = take(&mut self.job.fmt_file);
                            let r2 = w_close(&mut t1);
                            self.job.fmt_file = t1;
                            r2;
                            state = 3;
                            continue 'machine0;
                        }
                        let mut t3 = take(&mut self.job.fmt_file);
                        let r4 = w_close(&mut t3);
                        self.job.fmt_file = t3;
                        r4;
                        while self.input.loc() < self.input.limit()
                            && self.input.buffer[self.input.loc() as usize] as i32 == 32
                        {
                            self.input.set_loc(self.input.loc() + 1);
                        }
                    }
                    if self.equivalents.end_line_char() < 0
                        || self.equivalents.end_line_char() > 255
                    {
                        self.input.set_limit(self.input.limit() - 1);
                    } else {
                        self.input.buffer[self.input.limit() as usize] = self
                            .equivalents
                            .end_line_char() as u8;
                    };
                    self.fix_date_and_time();
                    self.math.magic_offset = (self.strings.str_start[894] - 144).0;
                    if self.errors.interaction == BATCH_MODE {
                        self.printer.selector = NO_PRINT;
                    } else {
                        self.printer.selector = TERM_ONLY;
                    };
                    if self.input.loc() < self.input.limit()
                        && self
                            .equivalents
                            .cat_code(
                                self.input.buffer[self.input.loc() as usize] as i32,
                            ) != ESCAPE
                    {
                        self.start_input()?;
                    }
                    self.errors.history = SPOTLESS;
                    self.main_control()?;
                    self.final_cleanup()?;
                    state = 2;
                }
                2 => {
                    self.close_files_and_terminate()?;
                    state = 3;
                }
                _ => {
                    self.job.ready_already = 0;
                    break 'machine0;
                }
            };
        };
        Ok(())
    }
}
