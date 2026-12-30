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
//! Part 51 of the book, §1517 to §1524.
//!
//! ## §1517
//!
//! This is it: the part of TeX that executes all those procedures we have
//! written.
//!
//! Well—almost. Let’s leave space for a few more routines that we may
//! have forgotten.
//!
//! ## §1518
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
//! ## §1521
//!
//! The present section goes directly to the log file instead of using
//! [`print`] commands, because there’s no need for these strings to take
//! up [`str_pool`] memory when a non-**stat** version of TeX is being used.
//!
//! ## §1524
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
//! Part 55 of the book, §1875.
//!
//! ## §1875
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
use crate::system::External;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::print::{NO_PRINT, Selector, TERM_AND_LOG, TERM_ONLY};
use crate::errors::{
    BATCH_MODE, ERROR_STOP_MODE, Exit, FATAL_ERROR_STOP, NONSTOP_MODE, SCROLL_MODE, SPOTLESS,
    WARNING_ISSUED,
};
use crate::memory::Pointer;
use crate::memory::word::{
    MAX_FONT_MAX, MAX_QUARTERWORD, MIN_QUARTERWORD, MemoryWord, WIDE_QUARTERWORD,
};
use crate::memory::nodes::*;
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
use crate::input::scan::*;
use crate::input::toks::*;
use crate::fonts::InternalFontNumber;
use crate::dvi::{EOP, ID_BYTE, POP, POST, POST_POST};
use crate::dvi::ship::DviIndex;
use crate::pdf::SUP_PDF_MEM_SIZE;
use crate::pdf::output::{PDF_OP_BUF_SIZE, PDF_OS_MAX_OBJS};
use crate::pdf::objects::{SUP_DEST_NAMES_SIZE, SUP_OBJ_TAB_SIZE};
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
use crate::etex::*;
use pascal_rt::{PascalFile, take, zero};

pub mod format;
pub mod debug;

/// A run of TeX, from its start to its end.
pub struct Job {
    /// Is some “constant” wrong?
    ///
    /// §13
    pub bad: i32,
    /// §1484
    pub format_ident: StrNumber,
    /// For input or output of format information.
    ///
    /// §1490
    pub fmt_file: PascalFile<MemoryWord>,
    /// A sacrifice of purity for economy.
    ///
    /// §1518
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
    /// §1520
    ///
    /// [`final_cleanup`]: crate::Tex::final_cleanup
    /// [`make_string`]: crate::strings::StringPool::make_string
    /// [`overflow`]: crate::Tex::overflow
    /// [`prepare_mag`]: crate::Tex::prepare_mag
    pub fn close_files_and_terminate(&mut self) -> Result<(), Exit> {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut l: i32 = 0;
        let mut is_root: bool = false;
        let mut is_names: bool = false;
        let mut root: i32 = 0;
        let mut outlines: i32 = 0;
        let mut threads: i32 = 0;
        let mut names_tree: i32 = 0;
        let mut dests: i32 = 0;
        let mut xref_offset_width: i32 = 0;
        let mut names_head: i32 = 0;
        let mut names_tail: i32 = 0;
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
        if !self.pdf_output.fixed_pdfoutput_set {
            self.fix_pdfoutput()?;
        }
        if self.pdf_output.fixed_pdfoutput > 0 {
            if self.errors.history == FATAL_ERROR_STOP {
                self.remove_pdffile();
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1694, &mut self.equivalents, &mut self.strings);
            } else {
                if self.dvi.total_pages == 0 {
                    self.printer
                        .print_nl(
                            StrNumber(988),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    if self.pdf_output.pdf_gone > 0 {
                        self.garbage_warning();
                    }
                } else {
                    if self.pdf_output.fixed_pdf_draftmode == 0 {
                        'l31: {
                            self.pdf_flush()?;
                            if self.dvi.total_pages % 6 != 0 {
                                self.pdf_objects
                                    .set_obj_info(
                                        self.pdf_objects.pdf_last_pages,
                                        self.dvi.total_pages % 6,
                                    );
                            }
                            self.flush_jbig2_page0_objects();
                            k = self.pdf_objects.head_tab[0];
                            while self.pdf_objects.obj_aux(k) == 0 {
                                self.pdf_warning(
                                    StrNumber(1182),
                                    StrNumber(1189),
                                    true,
                                    false,
                                );
                                self.printer
                                    .print_int(
                                        self.pdf_objects.obj_info(k),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(1190, &mut self.equivalents, &mut self.strings);
                                self.printer.print_ln();
                                self.printer.print_ln();
                                k = self.pdf_objects.obj_link(k);
                            }
                            self.pdf_objects.head_tab[0] = k;
                            k = self.pdf_objects.head_tab[0];
                            l = 0;
                            loop {
                                i = self.pdf_objects.obj_link(k);
                                self.pdf_objects.set_obj_link(k, l);
                                l = k;
                                k = i;
                                if k == 0 {
                                    break;
                                }
                            };
                            self.pdf_objects.head_tab[0] = l;
                            k = self.pdf_objects.head_tab[1];
                            self.pdf_objects.pages_tail = k;
                            l = 0;
                            loop {
                                i = self.pdf_objects.obj_link(k);
                                self.pdf_objects.set_obj_link(k, l);
                                l = k;
                                k = i;
                                if k == 0 {
                                    break;
                                }
                            };
                            self.pdf_objects.head_tab[1] = l;
                            k = self.pdf_objects.head_tab[4];
                            while k != 0 {
                                self.pdf_fix_dest(k)?;
                                k = self.pdf_objects.obj_link(k);
                            }
                            k = self.pdf_objects.head_tab[5];
                            while k != 0 {
                                self.pdf_fix_struct_dest(k);
                                k = self.pdf_objects.obj_link(k);
                            }
                            for i7 in 1..=self.fonts.font_ptr.0 {
                                k = i7;
                                if self.fonts.font_used[k as usize] && self.hasfmentry(k)
                                    && self.pdf_fonts.pdf_font_num[k as usize] < 0
                                {
                                    i = -self.pdf_fonts.pdf_font_num[k as usize];
                                    self.pdfassert(self.pdf_fonts.pdf_font_num[i as usize] > 0);
                                    for i8 in 0..=255 {
                                        j = i8;
                                        if self
                                            .pdf_fonts
                                            .pdf_char_marked(InternalFontNumber(k), j, &mut self.random)
                                        {
                                            self.pdf_fonts
                                                .pdf_mark_char(InternalFontNumber(i), j, &mut self.random);
                                        }
                                    }
                                    if self
                                        .strings
                                        .length(self.pdf_fonts.pdf_font_attr[i as usize]) == 0
                                        && self
                                            .strings
                                            .length(self.pdf_fonts.pdf_font_attr[k as usize]) != 0
                                    {
                                        self.pdf_fonts.pdf_font_attr[i as usize] = self
                                            .pdf_fonts
                                            .pdf_font_attr[k as usize];
                                    } else if self
                                        .strings
                                        .length(self.pdf_fonts.pdf_font_attr[k as usize]) == 0
                                        && self
                                            .strings
                                            .length(self.pdf_fonts.pdf_font_attr[i as usize]) != 0
                                    {
                                        self.pdf_fonts.pdf_font_attr[k as usize] = self
                                            .pdf_fonts
                                            .pdf_font_attr[i as usize];
                                    } else if self
                                        .strings
                                        .length(self.pdf_fonts.pdf_font_attr[i as usize]) != 0
                                        && self
                                            .strings
                                            .length(self.pdf_fonts.pdf_font_attr[k as usize]) != 0
                                        && !self
                                            .strings
                                            .str_eq_str(
                                                self.pdf_fonts.pdf_font_attr[i as usize],
                                                self.pdf_fonts.pdf_font_attr[k as usize],
                                            )
                                    {
                                        self.pdf_warning(
                                            StrNumber(1191),
                                            StrNumber(1192),
                                            true,
                                            false,
                                        );
                                        self.print_font_identifier(InternalFontNumber(i));
                                        self.printer
                                            .print(1193, &mut self.equivalents, &mut self.strings);
                                        self.print_font_identifier(InternalFontNumber(k));
                                        self.printer
                                            .print(1194, &mut self.equivalents, &mut self.strings);
                                        self.print_font_identifier(InternalFontNumber(i));
                                        self.printer.print_ln();
                                        self.printer.print_ln();
                                    }
                                }
                            }
                            self.pdf_page.fixed_gen_tounicode = self
                                .equivalents
                                .pdf_gen_tounicode();
                            k = self.pdf_objects.head_tab[2];
                            while k != 0 {
                                self.dvi.f = InternalFontNumber(
                                    self.pdf_objects.obj_info(k),
                                );
                                self.pdfassert(
                                    self.pdf_fonts.pdf_font_num[self.dvi.f.index()] > 0,
                                );
                                self.do_pdf_font(k, self.dvi.f.0);
                                k = self.pdf_objects.obj_link(k);
                            }
                            self.write_fontstuff();
                            a = self.pdf_objects.sys_obj_ptr + 1;
                            l = self.pdf_objects.head_tab[1];
                            k = self.pdf_objects.head_tab[0];
                            b = 0;
                            'l30: loop {
                                i = 0;
                                c = 0;
                                if self.pdf_objects.obj_link(l) == 0 {
                                    is_root = true;
                                } else {
                                    is_root = false;
                                };
                                loop {
                                    if !is_root {
                                        if i % 6 == 0 {
                                            self.pdf_objects.pdf_last_pages = self.pdf_new_objnum()?;
                                            if c == 0 {
                                                c = self.pdf_objects.pdf_last_pages;
                                            }
                                            self.pdf_objects
                                                .set_obj_link(
                                                    self.pdf_objects.pages_tail,
                                                    self.pdf_objects.pdf_last_pages,
                                                );
                                            self.pdf_objects.pages_tail = self
                                                .pdf_objects
                                                .pdf_last_pages;
                                            self.pdf_objects
                                                .set_obj_link(self.pdf_objects.pdf_last_pages, 0);
                                            self.pdf_objects
                                                .set_obj_info(
                                                    self.pdf_objects.pdf_last_pages,
                                                    self.pdf_objects.obj_info(l),
                                                );
                                        } else {
                                            self.pdf_objects
                                                .set_obj_info(
                                                    self.pdf_objects.pdf_last_pages,
                                                    self.pdf_objects.obj_info(self.pdf_objects.pdf_last_pages)
                                                        + self.pdf_objects.obj_info(l),
                                                );
                                        };
                                    }
                                    self.pdf_begin_dict(l, 1)?;
                                    self.pdf_print(StrNumber(1195))?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 10;
                                    self.pdf_output.pdf_ptr += 1;
                                    self.pdf_int_entry_ln(
                                        StrNumber(1177),
                                        self.pdf_objects.obj_info(l),
                                    )?;
                                    if !is_root {
                                        self.pdf_indirect_ln(
                                            StrNumber(1151),
                                            self.pdf_objects.pdf_last_pages,
                                        )?;
                                    }
                                    self.pdf_print(StrNumber(1196))?;
                                    j = 0;
                                    loop {
                                        self.pdf_print_int(k)?;
                                        self.pdf_print(StrNumber(1136))?;
                                        k = self.pdf_objects.obj_link(k);
                                        j += 1;
                                        if l < a && j == self.pdf_objects.obj_info(l) || k == 0
                                            || k == b && b != 0 || j == 6
                                        {
                                            break;
                                        }
                                    };
                                    self.pdf_output.remove_last_space();
                                    self.pdf_print(StrNumber(93))?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 10;
                                    self.pdf_output.pdf_ptr += 1;
                                    if k == 0 {
                                        k = self.pdf_objects.head_tab[1];
                                        self.pdf_objects.head_tab[1] = 0;
                                    }
                                    if is_root && self.equivalents.pdf_pages_attr() != 0 {
                                        self.pdf_print_toks_ln(
                                            Pointer(self.equivalents.pdf_pages_attr()),
                                        )?;
                                    }
                                    self.pdf_end_dict()?;
                                    i += 1;
                                    l = self.pdf_objects.obj_link(l);
                                    if l == c {
                                        break;
                                    }
                                };
                                b = c;
                                if l == 0 {
                                    break 'l30;
                                }
                            };
                            if self.extensions.pdf_first_outline != 0 {
                                self.pdf_new_dict(0, 0, 1)?;
                                outlines = self.pdf_objects.obj_ptr;
                                l = self.extensions.pdf_first_outline;
                                k = 0;
                                loop {
                                    k += 1;
                                    a = self
                                        .pdf_memory
                                        .open_subentries(Pointer(l), &mut self.pdf_objects);
                                    if self.pdf_objects.obj_info(l) > 0 {
                                        k += a;
                                    }
                                    self.pdf_objects
                                        .set_obj_outline_parent(
                                            l,
                                            self.pdf_objects.obj_ptr,
                                            &mut self.pdf_memory,
                                        );
                                    l = self.pdf_objects.obj_outline_next(l, &self.pdf_memory);
                                    if l == 0 {
                                        break;
                                    }
                                };
                                self.pdf_print(StrNumber(1174))?;
                                if self.pdf_output.pdf_os_mode
                                    && 1 + self.pdf_output.pdf_ptr
                                        > self.pdf_output.pdf_buf_size
                                {
                                    self.pdf_output.pdf_os_get_os_buf(1)?;
                                } else if !self.pdf_output.pdf_os_mode
                                    && 1 > self.pdf_output.pdf_buf_size
                                {
                                    return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                } else if !self.pdf_output.pdf_os_mode
                                    && 1 + self.pdf_output.pdf_ptr
                                        > self.pdf_output.pdf_buf_size
                                {
                                    self.pdf_flush()?;
                                }
                                ({
                                    if self.pdf_output.pdf_buf == 0 {
                                        &mut self.pdf_output.pdf_op_buf
                                    } else {
                                        &mut self.pdf_output.pdf_os_buf
                                    }
                                })[self.pdf_output.pdf_ptr as usize] = 10;
                                self.pdf_output.pdf_ptr += 1;
                                self.pdf_indirect_ln(
                                    StrNumber(1175),
                                    self.extensions.pdf_first_outline,
                                )?;
                                self.pdf_indirect_ln(
                                    StrNumber(1176),
                                    self.extensions.pdf_last_outline,
                                )?;
                                self.pdf_int_entry_ln(StrNumber(1177), k)?;
                                self.pdf_end_dict()?;
                                k = self.pdf_objects.head_tab[3];
                                while k != 0 {
                                    if self.pdf_objects.obj_outline_parent(k, &self.pdf_memory)
                                        == self.extensions.pdf_parent_outline
                                    {
                                        if self.pdf_objects.obj_outline_prev(k, &self.pdf_memory)
                                            == 0
                                        {
                                            self.extensions.pdf_first_outline = k;
                                        }
                                        if self.pdf_objects.obj_outline_next(k, &self.pdf_memory)
                                            == 0
                                        {
                                            self.extensions.pdf_last_outline = k;
                                        }
                                    }
                                    self.pdf_begin_dict(k, 1)?;
                                    self.pdf_indirect_ln(
                                        StrNumber(1178),
                                        self.pdf_objects.obj_outline_title(k, &self.pdf_memory),
                                    )?;
                                    self.pdf_indirect_ln(
                                        StrNumber(65),
                                        self
                                            .pdf_objects
                                            .obj_outline_action_objnum(k, &self.pdf_memory),
                                    )?;
                                    if self.pdf_objects.obj_outline_parent(k, &self.pdf_memory)
                                        != 0
                                    {
                                        self.pdf_indirect_ln(
                                            StrNumber(1151),
                                            self.pdf_objects.obj_outline_parent(k, &self.pdf_memory),
                                        )?;
                                    }
                                    if self.pdf_objects.obj_outline_prev(k, &self.pdf_memory)
                                        != 0
                                    {
                                        self.pdf_indirect_ln(
                                            StrNumber(1179),
                                            self.pdf_objects.obj_outline_prev(k, &self.pdf_memory),
                                        )?;
                                    }
                                    if self.pdf_objects.obj_outline_next(k, &self.pdf_memory)
                                        != 0
                                    {
                                        self.pdf_indirect_ln(
                                            StrNumber(1180),
                                            self.pdf_objects.obj_outline_next(k, &self.pdf_memory),
                                        )?;
                                    }
                                    if self.pdf_objects.obj_outline_first(k, &self.pdf_memory)
                                        != 0
                                    {
                                        self.pdf_indirect_ln(
                                            StrNumber(1175),
                                            self.pdf_objects.obj_outline_first(k, &self.pdf_memory),
                                        )?;
                                    }
                                    if self.pdf_objects.obj_outline_last(k, &self.pdf_memory)
                                        != 0
                                    {
                                        self.pdf_indirect_ln(
                                            StrNumber(1176),
                                            self.pdf_objects.obj_outline_last(k, &self.pdf_memory),
                                        )?;
                                    }
                                    if self.pdf_objects.obj_info(k) != 0 {
                                        self.pdf_int_entry_ln(
                                            StrNumber(1177),
                                            self.pdf_objects.obj_info(k),
                                        )?;
                                    }
                                    if self.pdf_objects.obj_outline_attr(k, &self.pdf_memory)
                                        != 0
                                    {
                                        self.pdf_print_toks_ln(
                                            self.pdf_objects.obj_outline_attr(k, &self.pdf_memory),
                                        )?;
                                        self.memory
                                            .delete_token_ref(
                                                self.pdf_objects.obj_outline_attr(k, &self.pdf_memory),
                                            );
                                        self.pdf_objects
                                            .set_obj_outline_attr(k, Pointer(0), &mut self.pdf_memory);
                                    }
                                    self.pdf_end_dict()?;
                                    k = self.pdf_objects.obj_link(k);
                                }
                            } else {
                                outlines = 0;
                            };
                            if self.extensions.pdf_dest_names_ptr == 0 {
                                dests = 0;
                                break 'l31;
                            }
                            self.extensions
                                .sort_dest_names(
                                    0,
                                    self.extensions.pdf_dest_names_ptr - 1,
                                    &mut self.strings,
                                );
                            names_head = 0;
                            names_tail = 0;
                            k = 0;
                            is_names = true;
                            b = 0;
                            loop {
                                loop {
                                    self.pdf_create_obj(0, 0)?;
                                    l = self.pdf_objects.obj_ptr;
                                    if b == 0 {
                                        b = l;
                                    }
                                    if names_head == 0 {
                                        names_head = l;
                                        names_tail = l;
                                    } else {
                                        self.pdf_objects.set_obj_link(names_tail, l);
                                        names_tail = l;
                                    };
                                    self.pdf_objects.set_obj_link(names_tail, 0);
                                    self.pdf_begin_dict(l, 1)?;
                                    j = 0;
                                    if is_names {
                                        self.pdf_objects
                                            .set_obj_info(
                                                l,
                                                self.extensions.dest_names[k as usize].objname.0,
                                            );
                                        self.pdf_print(StrNumber(1198))?;
                                        loop {
                                            self.pdf_print_str(
                                                self.extensions.dest_names[k as usize].objname,
                                            )?;
                                            if self.pdf_output.pdf_os_mode
                                                && 1 + self.pdf_output.pdf_ptr
                                                    > self.pdf_output.pdf_buf_size
                                            {
                                                self.pdf_output.pdf_os_get_os_buf(1)?;
                                            } else if !self.pdf_output.pdf_os_mode
                                                && 1 > self.pdf_output.pdf_buf_size
                                            {
                                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                            } else if !self.pdf_output.pdf_os_mode
                                                && 1 + self.pdf_output.pdf_ptr
                                                    > self.pdf_output.pdf_buf_size
                                            {
                                                self.pdf_flush()?;
                                            }
                                            ({
                                                if self.pdf_output.pdf_buf == 0 {
                                                    &mut self.pdf_output.pdf_op_buf
                                                } else {
                                                    &mut self.pdf_output.pdf_os_buf
                                                }
                                            })[self.pdf_output.pdf_ptr as usize] = 32;
                                            self.pdf_output.pdf_ptr += 1;
                                            self.pdf_print_int(
                                                self.extensions.dest_names[k as usize].objnum,
                                            )?;
                                            self.pdf_print(StrNumber(1136))?;
                                            j += 1;
                                            k += 1;
                                            if j == 6 || k == self.extensions.pdf_dest_names_ptr {
                                                break;
                                            }
                                        };
                                        self.pdf_output.remove_last_space();
                                        self.pdf_print(StrNumber(93))?;
                                        if self.pdf_output.pdf_os_mode
                                            && 1 + self.pdf_output.pdf_ptr
                                                > self.pdf_output.pdf_buf_size
                                        {
                                            self.pdf_output.pdf_os_get_os_buf(1)?;
                                        } else if !self.pdf_output.pdf_os_mode
                                            && 1 > self.pdf_output.pdf_buf_size
                                        {
                                            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                        } else if !self.pdf_output.pdf_os_mode
                                            && 1 + self.pdf_output.pdf_ptr
                                                > self.pdf_output.pdf_buf_size
                                        {
                                            self.pdf_flush()?;
                                        }
                                        ({
                                            if self.pdf_output.pdf_buf == 0 {
                                                &mut self.pdf_output.pdf_op_buf
                                            } else {
                                                &mut self.pdf_output.pdf_os_buf
                                            }
                                        })[self.pdf_output.pdf_ptr as usize] = 10;
                                        self.pdf_output.pdf_ptr += 1;
                                        self.pdf_objects
                                            .set_obj_aux(
                                                l,
                                                self.extensions.dest_names[(k - 1) as usize].objname.0,
                                            );
                                        if k == self.extensions.pdf_dest_names_ptr {
                                            is_names = false;
                                            k = names_head;
                                            b = 0;
                                        }
                                    } else {
                                        self.pdf_objects
                                            .set_obj_info(l, self.pdf_objects.obj_info(k));
                                        self.pdf_print(StrNumber(1196))?;
                                        loop {
                                            self.pdf_print_int(k)?;
                                            self.pdf_print(StrNumber(1136))?;
                                            j += 1;
                                            self.pdf_objects
                                                .set_obj_aux(l, self.pdf_objects.obj_aux(k));
                                            k = self.pdf_objects.obj_link(k);
                                            if j == 6 || k == b || self.pdf_objects.obj_link(k) == 0 {
                                                break;
                                            }
                                        };
                                        self.pdf_output.remove_last_space();
                                        self.pdf_print(StrNumber(93))?;
                                        if self.pdf_output.pdf_os_mode
                                            && 1 + self.pdf_output.pdf_ptr
                                                > self.pdf_output.pdf_buf_size
                                        {
                                            self.pdf_output.pdf_os_get_os_buf(1)?;
                                        } else if !self.pdf_output.pdf_os_mode
                                            && 1 > self.pdf_output.pdf_buf_size
                                        {
                                            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                        } else if !self.pdf_output.pdf_os_mode
                                            && 1 + self.pdf_output.pdf_ptr
                                                > self.pdf_output.pdf_buf_size
                                        {
                                            self.pdf_flush()?;
                                        }
                                        ({
                                            if self.pdf_output.pdf_buf == 0 {
                                                &mut self.pdf_output.pdf_op_buf
                                            } else {
                                                &mut self.pdf_output.pdf_os_buf
                                            }
                                        })[self.pdf_output.pdf_ptr as usize] = 10;
                                        self.pdf_output.pdf_ptr += 1;
                                        if k == b {
                                            b = 0;
                                        }
                                    };
                                    self.pdf_print(StrNumber(1199))?;
                                    self.pdf_print_str(
                                        StrNumber(self.pdf_objects.obj_info(l)),
                                    )?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 32;
                                    self.pdf_output.pdf_ptr += 1;
                                    self.pdf_print_str(StrNumber(self.pdf_objects.obj_aux(l)))?;
                                    self.pdf_print(StrNumber(93))?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 10;
                                    self.pdf_output.pdf_ptr += 1;
                                    self.pdf_end_dict()?;
                                    if b == 0 {
                                        break;
                                    }
                                };
                                if k == l {
                                    dests = l;
                                    break 'l31;
                                }
                            };
                        };
                        if dests != 0 || self.extensions.pdf_names_toks != 0 {
                            self.pdf_new_dict(0, 0, 1)?;
                            if dests != 0 {
                                self.pdf_indirect_ln(StrNumber(1197), dests)?;
                            }
                            if self.extensions.pdf_names_toks != 0 {
                                self.pdf_print_toks_ln(self.extensions.pdf_names_toks)?;
                                self.memory
                                    .delete_token_ref(self.extensions.pdf_names_toks);
                                self.extensions.pdf_names_toks = Pointer(0);
                            }
                            self.pdf_end_dict()?;
                            names_tree = self.pdf_objects.obj_ptr;
                        } else {
                            names_tree = 0;
                        };
                        if self.pdf_objects.head_tab[9] != 0 {
                            self.pdf_new_obj(0, 0, 1)?;
                            threads = self.pdf_objects.obj_ptr;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 91;
                            self.pdf_output.pdf_ptr += 1;
                            k = self.pdf_objects.head_tab[9];
                            while k != 0 {
                                self.pdf_print_int(k)?;
                                self.pdf_print(StrNumber(1136))?;
                                k = self.pdf_objects.obj_link(k);
                            }
                            self.pdf_output.remove_last_space();
                            self.pdf_print(StrNumber(93))?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            self.pdf_end_obj()?;
                            k = self.pdf_objects.head_tab[9];
                            while k != 0 {
                                self.out_thread(k)?;
                                k = self.pdf_objects.obj_link(k);
                            }
                        } else {
                            threads = 0;
                        };
                        self.pdf_new_dict(0, 0, 1)?;
                        root = self.pdf_objects.obj_ptr;
                        self.pdf_print(StrNumber(1200))?;
                        if self.pdf_output.pdf_os_mode
                            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                        {
                            self.pdf_output.pdf_os_get_os_buf(1)?;
                        } else if !self.pdf_output.pdf_os_mode
                            && 1 > self.pdf_output.pdf_buf_size
                        {
                            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                        } else if !self.pdf_output.pdf_os_mode
                            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                        {
                            self.pdf_flush()?;
                        }
                        ({
                            if self.pdf_output.pdf_buf == 0 {
                                &mut self.pdf_output.pdf_op_buf
                            } else {
                                &mut self.pdf_output.pdf_os_buf
                            }
                        })[self.pdf_output.pdf_ptr as usize] = 10;
                        self.pdf_output.pdf_ptr += 1;
                        self.pdf_indirect_ln(
                            StrNumber(1201),
                            self.pdf_objects.pdf_last_pages,
                        )?;
                        if threads != 0 {
                            self.pdf_indirect_ln(StrNumber(1202), threads)?;
                        }
                        if outlines != 0 {
                            self.pdf_indirect_ln(StrNumber(1203), outlines)?;
                        }
                        if names_tree != 0 {
                            self.pdf_indirect_ln(StrNumber(1204), names_tree)?;
                        }
                        if self.extensions.pdf_catalog_toks != 0 {
                            self.pdf_print_toks_ln(self.extensions.pdf_catalog_toks)?;
                            self.memory
                                .delete_token_ref(self.extensions.pdf_catalog_toks);
                            self.extensions.pdf_catalog_toks = Pointer(0);
                        }
                        if self.extensions.pdf_catalog_openaction != 0 {
                            self.pdf_indirect_ln(
                                StrNumber(1205),
                                self.extensions.pdf_catalog_openaction,
                            )?;
                        }
                        self.pdf_end_dict()?;
                        if self.equivalents.pdf_omit_info_dict() == 0 {
                            self.pdf_print_info()?;
                        }
                        if self.pdf_output.pdf_os_enable {
                            self.pdf_output.pdf_os_switch(true);
                            self.pdf_os_write_objstream()?;
                            self.pdf_flush()?;
                            self.pdf_output.pdf_os_switch(false);
                            self.pdf_new_dict(0, 0, 0)?;
                            if self.pdf_objects.obj_offset(self.pdf_objects.sys_obj_ptr)
                                as f64 / 256.0 > 16777215.0
                            {
                                xref_offset_width = 5;
                            } else if self
                                .pdf_objects
                                .obj_offset(self.pdf_objects.sys_obj_ptr) > 16777215
                            {
                                xref_offset_width = 4;
                            } else if self
                                .pdf_objects
                                .obj_offset(self.pdf_objects.sys_obj_ptr) > 65535
                            {
                                xref_offset_width = 3;
                            } else {
                                xref_offset_width = 2;
                            };
                            l = 0;
                            self.pdf_objects.set_obj_offset(l, -2);
                            for i3 in 1..=self.pdf_objects.sys_obj_ptr {
                                k = i3;
                                if !self.pdf_objects.is_obj_written(k) {
                                    self.pdf_objects.set_obj_link(l, k);
                                    l = k;
                                }
                            }
                            self.pdf_objects.set_obj_link(l, 0);
                            self.pdf_print(StrNumber(1222))?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            self.pdf_print(StrNumber(1223))?;
                            self.pdf_print_int(self.pdf_objects.obj_ptr + 1)?;
                            self.pdf_print(StrNumber(93))?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            self.pdf_int_entry_ln(
                                StrNumber(1224),
                                self.pdf_objects.obj_ptr + 1,
                            )?;
                            self.pdf_print(StrNumber(1225))?;
                            self.pdf_print_int(xref_offset_width)?;
                            self.pdf_print(StrNumber(1226))?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            self.pdf_indirect_ln(StrNumber(1227), root)?;
                            if self.equivalents.pdf_omit_info_dict() == 0 {
                                self.pdf_indirect_ln(
                                    StrNumber(1228),
                                    self.pdf_objects.obj_ptr - 1,
                                )?;
                            }
                            if self.extensions.pdf_trailer_toks != 0 {
                                self.pdf_print_toks_ln(self.extensions.pdf_trailer_toks)?;
                                self.memory
                                    .delete_token_ref(self.extensions.pdf_trailer_toks);
                                self.extensions.pdf_trailer_toks = Pointer(0);
                            }
                            if self.extensions.pdf_trailer_id_toks != 0 {
                                self.print_id_alt(self.extensions.pdf_trailer_id_toks.0);
                            } else {
                                self.print_id(self.files.output_file_name.0);
                            };
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            self.pdf_begin_stream()?;
                            for i4 in 0..=self.pdf_objects.sys_obj_ptr {
                                k = i4;
                                if !self.pdf_objects.is_obj_written(k) {
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 0;
                                    self.pdf_output.pdf_ptr += 1;
                                    self.pdf_out_bytes(
                                        self.pdf_objects.obj_link(k),
                                        xref_offset_width,
                                    )?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 255;
                                    self.pdf_output.pdf_ptr += 1;
                                } else if self.pdf_objects.obj_os_idx(k) == -1 {
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 1;
                                    self.pdf_output.pdf_ptr += 1;
                                    self.pdf_out_bytes(
                                        self.pdf_objects.obj_offset(k),
                                        xref_offset_width,
                                    )?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 0;
                                    self.pdf_output.pdf_ptr += 1;
                                } else {
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 2;
                                    self.pdf_output.pdf_ptr += 1;
                                    self.pdf_out_bytes(
                                        self.pdf_objects.obj_offset(k),
                                        xref_offset_width,
                                    )?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = self
                                        .pdf_objects
                                        .obj_os_idx(k) as u8;
                                    self.pdf_output.pdf_ptr += 1;
                                };
                            }
                            self.pdf_end_stream()?;
                            self.pdf_flush()?;
                        } else {
                            l = 0;
                            self.pdf_objects.set_obj_offset(l, -2);
                            for i5 in 1..=self.pdf_objects.sys_obj_ptr {
                                k = i5;
                                if !self.pdf_objects.is_obj_written(k) {
                                    self.pdf_objects.set_obj_link(l, k);
                                    l = k;
                                }
                            }
                            self.pdf_objects.set_obj_link(l, 0);
                            self.pdf_output.pdf_save_offset = self
                                .pdf_output
                                .pdf_offset();
                            self.pdf_print(StrNumber(1217))?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            self.pdf_print(StrNumber(1218))?;
                            self.pdf_print_int(self.pdf_objects.obj_ptr + 1)?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            self.pdf_print_fw_int(self.pdf_objects.obj_link(0), 10)?;
                            self.pdf_print(StrNumber(1219))?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            for i6 in 1..=self.pdf_objects.obj_ptr {
                                k = i6;
                                if !self.pdf_objects.is_obj_written(k) {
                                    self.pdf_print_fw_int(self.pdf_objects.obj_link(k), 10)?;
                                    self.pdf_print(StrNumber(1220))?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 10;
                                    self.pdf_output.pdf_ptr += 1;
                                } else {
                                    self.pdf_print_fw_int(self.pdf_objects.obj_offset(k), 10)?;
                                    self.pdf_print(StrNumber(1221))?;
                                    if self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_output.pdf_os_get_os_buf(1)?;
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 > self.pdf_output.pdf_buf_size
                                    {
                                        return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                                    } else if !self.pdf_output.pdf_os_mode
                                        && 1 + self.pdf_output.pdf_ptr
                                            > self.pdf_output.pdf_buf_size
                                    {
                                        self.pdf_flush()?;
                                    }
                                    ({
                                        if self.pdf_output.pdf_buf == 0 {
                                            &mut self.pdf_output.pdf_op_buf
                                        } else {
                                            &mut self.pdf_output.pdf_os_buf
                                        }
                                    })[self.pdf_output.pdf_ptr as usize] = 10;
                                    self.pdf_output.pdf_ptr += 1;
                                };
                            }
                        };
                        if !self.pdf_output.pdf_os_enable {
                            self.pdf_print(StrNumber(1229))?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                            self.pdf_print(StrNumber(1230))?;
                            self.pdf_int_entry_ln(
                                StrNumber(1224),
                                self.pdf_objects.sys_obj_ptr + 1,
                            )?;
                            self.pdf_indirect_ln(StrNumber(1227), root)?;
                            if self.equivalents.pdf_omit_info_dict() == 0 {
                                self.pdf_indirect_ln(
                                    StrNumber(1228),
                                    self.pdf_objects.sys_obj_ptr,
                                )?;
                            }
                            if self.extensions.pdf_trailer_toks != 0 {
                                self.pdf_print_toks_ln(self.extensions.pdf_trailer_toks)?;
                                self.memory
                                    .delete_token_ref(self.extensions.pdf_trailer_toks);
                                self.extensions.pdf_trailer_toks = Pointer(0);
                            }
                            if self.extensions.pdf_trailer_id_toks != 0 {
                                self.print_id_alt(self.extensions.pdf_trailer_id_toks.0);
                            } else {
                                self.print_id(self.files.output_file_name.0);
                            };
                            self.pdf_print(StrNumber(1231))?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                        }
                        self.pdf_print(StrNumber(1232))?;
                        if self.pdf_output.pdf_os_mode
                            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                        {
                            self.pdf_output.pdf_os_get_os_buf(1)?;
                        } else if !self.pdf_output.pdf_os_mode
                            && 1 > self.pdf_output.pdf_buf_size
                        {
                            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                        } else if !self.pdf_output.pdf_os_mode
                            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                        {
                            self.pdf_flush()?;
                        }
                        ({
                            if self.pdf_output.pdf_buf == 0 {
                                &mut self.pdf_output.pdf_op_buf
                            } else {
                                &mut self.pdf_output.pdf_os_buf
                            }
                        })[self.pdf_output.pdf_ptr as usize] = 10;
                        self.pdf_output.pdf_ptr += 1;
                        if self.pdf_output.pdf_os_enable {
                            self.pdf_print_int(
                                self.pdf_objects.obj_offset(self.pdf_objects.sys_obj_ptr),
                            )?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                        } else {
                            self.pdf_print_int(self.pdf_output.pdf_save_offset)?;
                            if self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_output.pdf_os_get_os_buf(1)?;
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 > self.pdf_output.pdf_buf_size
                            {
                                return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                            } else if !self.pdf_output.pdf_os_mode
                                && 1 + self.pdf_output.pdf_ptr
                                    > self.pdf_output.pdf_buf_size
                            {
                                self.pdf_flush()?;
                            }
                            ({
                                if self.pdf_output.pdf_buf == 0 {
                                    &mut self.pdf_output.pdf_op_buf
                                } else {
                                    &mut self.pdf_output.pdf_os_buf
                                }
                            })[self.pdf_output.pdf_ptr as usize] = 10;
                            self.pdf_output.pdf_ptr += 1;
                        };
                        self.pdf_print(StrNumber(1233))?;
                        if self.pdf_output.pdf_os_mode
                            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                        {
                            self.pdf_output.pdf_os_get_os_buf(1)?;
                        } else if !self.pdf_output.pdf_os_mode
                            && 1 > self.pdf_output.pdf_buf_size
                        {
                            return Err(Exit::Overflow(StrNumber(994), PDF_OP_BUF_SIZE));
                        } else if !self.pdf_output.pdf_os_mode
                            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
                        {
                            self.pdf_flush()?;
                        }
                        ({
                            if self.pdf_output.pdf_buf == 0 {
                                &mut self.pdf_output.pdf_op_buf
                            } else {
                                &mut self.pdf_output.pdf_os_buf
                            }
                        })[self.pdf_output.pdf_ptr as usize] = 10;
                        self.pdf_output.pdf_ptr += 1;
                        self.pdf_flush()?;
                        self.printer
                            .print_nl(
                                StrNumber(989),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.equivalents
                            .print_file_name(
                                0,
                                self.files.output_file_name.0,
                                0,
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print(288, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int(
                                self.dvi.total_pages,
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(990, &mut self.equivalents, &mut self.strings);
                        if self.dvi.total_pages != 1 {
                            self.printer
                                .print_char(115, &mut self.equivalents, &mut self.strings);
                        }
                        self.printer
                            .print(991, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int(
                                self.pdf_output.pdf_offset(),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(992, &mut self.equivalents, &mut self.strings);
                    }
                    self.libpdffinish();
                    if self.pdf_output.fixed_pdf_draftmode == 0 {
                        let mut t9 = take(&mut self.pdf_output.pdf_file);
                        let r10 = b_close(&mut t9);
                        self.pdf_output.pdf_file = t9;
                        r10;
                    } else {
                        self.pdf_warning(StrNumber(0), StrNumber(1181), true, true);
                    };
                };
                if self.files.log_opened {
                    self.printer.log_file.write_ln();
                    self.printer.log_file.write_text(b"PDF statistics:");
                    self.printer.log_file.write_ln();
                    self.printer.log_file.write_char(b' ');
                    self.printer.log_file.write_int(self.pdf_objects.obj_ptr, 1);
                    self.printer.log_file.write_text(b" PDF objects out of ");
                    self.printer.log_file.write_int(self.pdf_objects.obj_tab_size, 1);
                    self.printer.log_file.write_text(b" (max. ");
                    self.printer.log_file.write_int(SUP_OBJ_TAB_SIZE, 1);
                    self.printer.log_file.write_char(b')');
                    self.printer.log_file.write_ln();
                    if self.pdf_output.pdf_os_cntr > 0 {
                        self.printer.log_file.write_char(b' ');
                        self.printer
                            .log_file
                            .write_int(
                                ((self.pdf_output.pdf_os_cntr - 1) * PDF_OS_MAX_OBJS
                                    + self.pdf_output.pdf_os_objidx + 1)
                                    .0,
                                1,
                            );
                        self.printer.log_file.write_text(b" compressed objects within ");
                        self.printer.log_file.write_int(self.pdf_output.pdf_os_cntr, 1);
                        self.printer.log_file.write_text(b" object stream");
                        if self.pdf_output.pdf_os_cntr > 1 {
                            self.printer.log_file.write_char(b's');
                        }
                        self.printer.log_file.write_ln();
                    }
                    self.printer.log_file.write_char(b' ');
                    self.printer
                        .log_file
                        .write_int(self.extensions.pdf_dest_names_ptr, 1);
                    self.printer.log_file.write_text(b" named destinations out of ");
                    self.printer.log_file.write_int(self.extensions.dest_names_size, 1);
                    self.printer.log_file.write_text(b" (max. ");
                    self.printer.log_file.write_int(SUP_DEST_NAMES_SIZE, 1);
                    self.printer.log_file.write_char(b')');
                    self.printer.log_file.write_ln();
                    self.printer.log_file.write_char(b' ');
                    self.printer.log_file.write_int(self.pdf_memory.pdf_mem_ptr, 1);
                    self.printer
                        .log_file
                        .write_text(b" words of extra memory for PDF output out of ");
                    self.printer.log_file.write_int(self.pdf_memory.pdf_mem_size, 1);
                    self.printer.log_file.write_text(b" (max. ");
                    self.printer.log_file.write_int(SUP_PDF_MEM_SIZE, 1);
                    self.printer.log_file.write_char(b')');
                    self.printer.log_file.write_ln();
                }
            };
        } else {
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
                    .print_nl(StrNumber(988), &mut self.equivalents, &mut self.strings);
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
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (self.dvi.max_push / 256)
                    as u8;
                self.dvi.dvi_ptr += 1;
                if self.dvi.dvi_ptr == self.dvi.dvi_limit {
                    self.dvi.dvi_swap();
                }
                self.dvi.dvi_buf[self.dvi.dvi_ptr.index()] = (self.dvi.max_push % 256)
                    as u8;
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
                    .print_nl(StrNumber(989), &mut self.equivalents, &mut self.strings);
                self.equivalents
                    .print_file_name(
                        0,
                        self.files.output_file_name.0,
                        0,
                        &mut self.printer,
                        &mut self.strings,
                    );
                self.printer.print(288, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.dvi.total_pages,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(990, &mut self.equivalents, &mut self.strings);
                if self.dvi.total_pages != 1 {
                    self.printer
                        .print_char(115, &mut self.equivalents, &mut self.strings);
                }
                self.printer.print(991, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (self.dvi.dvi_offset + self.dvi.dvi_ptr).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(992, &mut self.equivalents, &mut self.strings);
                let mut t11 = take(&mut self.dvi.dvi_file);
                let r12 = b_close(&mut t11);
                self.dvi.dvi_file = t11;
                r12;
            };
        };
        if self.files.log_opened {
            self.printer.log_file.write_ln();
            let mut t13 = take(&mut self.printer.log_file);
            let r14 = a_close(&mut t13);
            self.printer.log_file = t13;
            r14;
            self.printer.selector = Selector(self.printer.selector.0 - 2);
            if self.printer.selector == TERM_ONLY {
                self.printer
                    .print_nl(StrNumber(1695), &mut self.equivalents, &mut self.strings);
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
    /// §1522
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
                self.input.end_file_reading(&mut self.etex, &mut self.memory);
            };
        }
        while self.input.open_parens > 0 {
            self.printer.print(1696, &mut self.equivalents, &mut self.strings);
            self.input.open_parens -= 1;
        }
        if self.groups.cur_level > LEVEL_ONE {
            self.printer
                .print_nl(StrNumber(40), &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(1697), &mut self.equivalents, &mut self.strings);
            self.printer.print(1698, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.groups.cur_level - LEVEL_ONE,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
            if self.etex.etex_ex() {
                self.show_save_groups();
            }
        }
        while self.conditionals.cond_ptr != 0 {
            self.printer
                .print_nl(StrNumber(40), &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(1697), &mut self.equivalents, &mut self.strings);
            self.printer.print(1699, &mut self.equivalents, &mut self.strings);
            self.print_cmd_chr(IF_TEST, self.conditionals.cur_if);
            if self.conditionals.if_line != 0 {
                self.printer.print(1700, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.conditionals.if_line,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            self.printer.print(1701, &mut self.equivalents, &mut self.strings);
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
                            StrNumber(1702),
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
            if self.etex.sa_mark() != 0 {
                if self.etex.do_marks(3, 0, self.etex.sa_mark(), &mut self.memory) {
                    self.etex.set_sa_mark(Pointer(0));
                }
            }
            for i1 in LAST_BOX_CODE..=VSPLIT_CODE {
                c = i1;
                self.memory.flush_node_list(self.etex.disc_ptr[(c - 1) as usize])?;
            }
            if self.page.last_glue != 268435455 {
                self.memory.delete_glue_ref(self.page.last_glue);
            }
            self.store_fmt_file()?;
            return Ok(());
            self.printer
                .print_nl(StrNumber(1703), &mut self.equivalents, &mut self.strings);
            return Ok(());
        }
        Ok(())
    }

    /// Initialize all the primitives.
    ///
    /// §1523
    pub fn init_prim(&mut self) -> Result<(), Exit> {
        self.equivalents.no_new_control_sequence = false;
        self.input.first = 0;
        self.primitive(StrNumber(388), ASSIGN_GLUE, 626628)?;
        self.primitive(StrNumber(389), ASSIGN_GLUE, 626629)?;
        self.primitive(StrNumber(390), ASSIGN_GLUE, 626630)?;
        self.primitive(StrNumber(391), ASSIGN_GLUE, 626631)?;
        self.primitive(StrNumber(392), ASSIGN_GLUE, 626632)?;
        self.primitive(StrNumber(393), ASSIGN_GLUE, 626633)?;
        self.primitive(StrNumber(394), ASSIGN_GLUE, 626634)?;
        self.primitive(StrNumber(395), ASSIGN_GLUE, 626635)?;
        self.primitive(StrNumber(396), ASSIGN_GLUE, 626636)?;
        self.primitive(StrNumber(397), ASSIGN_GLUE, 626637)?;
        self.primitive(StrNumber(398), ASSIGN_GLUE, 626638)?;
        self.primitive(StrNumber(399), ASSIGN_GLUE, 626639)?;
        self.primitive(StrNumber(400), ASSIGN_GLUE, 626640)?;
        self.primitive(StrNumber(401), ASSIGN_GLUE, 626641)?;
        self.primitive(StrNumber(402), ASSIGN_GLUE, 626642)?;
        self.primitive(StrNumber(403), ASSIGN_MU_GLUE, 626643)?;
        self.primitive(StrNumber(404), ASSIGN_MU_GLUE, 626644)?;
        self.primitive(StrNumber(405), ASSIGN_MU_GLUE, 626645)?;
        self.primitive(StrNumber(409), ASSIGN_TOKS, OUTPUT_ROUTINE_LOC)?;
        self.primitive(StrNumber(410), ASSIGN_TOKS, EVERY_PAR_LOC)?;
        self.primitive(StrNumber(411), ASSIGN_TOKS, EVERY_MATH_LOC)?;
        self.primitive(StrNumber(412), ASSIGN_TOKS, EVERY_DISPLAY_LOC)?;
        self.primitive(StrNumber(413), ASSIGN_TOKS, EVERY_HBOX_LOC)?;
        self.primitive(StrNumber(414), ASSIGN_TOKS, EVERY_VBOX_LOC)?;
        self.primitive(StrNumber(415), ASSIGN_TOKS, EVERY_JOB_LOC)?;
        self.primitive(StrNumber(416), ASSIGN_TOKS, EVERY_CR_LOC)?;
        self.primitive(StrNumber(417), ASSIGN_TOKS, ERR_HELP_LOC)?;
        self.primitive(StrNumber(418), ASSIGN_TOKS, PDF_PAGES_ATTR_LOC)?;
        self.primitive(StrNumber(419), ASSIGN_TOKS, PDF_PAGE_ATTR_LOC)?;
        self.primitive(StrNumber(420), ASSIGN_TOKS, PDF_PAGE_RESOURCES_LOC)?;
        self.primitive(StrNumber(421), ASSIGN_TOKS, PDF_PK_MODE_LOC)?;
        self.primitive(StrNumber(435), ASSIGN_INT, 629018)?;
        self.primitive(StrNumber(436), ASSIGN_INT, 629019)?;
        self.primitive(StrNumber(437), ASSIGN_INT, 629020)?;
        self.primitive(StrNumber(438), ASSIGN_INT, 629021)?;
        self.primitive(StrNumber(439), ASSIGN_INT, 629022)?;
        self.primitive(StrNumber(440), ASSIGN_INT, 629023)?;
        self.primitive(StrNumber(441), ASSIGN_INT, 629024)?;
        self.primitive(StrNumber(442), ASSIGN_INT, 629025)?;
        self.primitive(StrNumber(443), ASSIGN_INT, 629026)?;
        self.primitive(StrNumber(444), ASSIGN_INT, 629027)?;
        self.primitive(StrNumber(445), ASSIGN_INT, 629028)?;
        self.primitive(StrNumber(446), ASSIGN_INT, 629029)?;
        self.primitive(StrNumber(447), ASSIGN_INT, 629030)?;
        self.primitive(StrNumber(448), ASSIGN_INT, 629031)?;
        self.primitive(StrNumber(449), ASSIGN_INT, 629032)?;
        self.primitive(StrNumber(450), ASSIGN_INT, 629033)?;
        self.primitive(StrNumber(451), ASSIGN_INT, 629034)?;
        self.primitive(StrNumber(452), ASSIGN_INT, 629035)?;
        self.primitive(StrNumber(453), ASSIGN_INT, 629036)?;
        self.primitive(StrNumber(454), ASSIGN_INT, 629037)?;
        self.primitive(StrNumber(455), ASSIGN_INT, 629038)?;
        self.primitive(StrNumber(456), ASSIGN_INT, 629039)?;
        self.primitive(StrNumber(457), ASSIGN_INT, 629040)?;
        self.primitive(StrNumber(458), ASSIGN_INT, 629041)?;
        self.primitive(StrNumber(459), ASSIGN_INT, 629042)?;
        self.primitive(StrNumber(460), ASSIGN_INT, 629043)?;
        self.primitive(StrNumber(461), ASSIGN_INT, 629044)?;
        self.primitive(StrNumber(462), ASSIGN_INT, 629045)?;
        self.primitive(StrNumber(463), ASSIGN_INT, 629046)?;
        self.primitive(StrNumber(464), ASSIGN_INT, 629047)?;
        self.primitive(StrNumber(465), ASSIGN_INT, 629048)?;
        self.primitive(StrNumber(466), ASSIGN_INT, 629049)?;
        self.primitive(StrNumber(467), ASSIGN_INT, 629050)?;
        self.primitive(StrNumber(468), ASSIGN_INT, 629051)?;
        self.primitive(StrNumber(469), ASSIGN_INT, 629052)?;
        self.primitive(StrNumber(470), ASSIGN_INT, 629053)?;
        self.primitive(StrNumber(471), ASSIGN_INT, 629054)?;
        self.primitive(StrNumber(472), ASSIGN_INT, 629055)?;
        self.primitive(StrNumber(473), ASSIGN_INT, 629056)?;
        self.primitive(StrNumber(474), ASSIGN_INT, 629057)?;
        self.primitive(StrNumber(475), ASSIGN_INT, 629058)?;
        self.primitive(StrNumber(476), ASSIGN_INT, 629059)?;
        self.primitive(StrNumber(477), ASSIGN_INT, 629060)?;
        self.primitive(StrNumber(478), ASSIGN_INT, 629061)?;
        self.primitive(StrNumber(479), ASSIGN_INT, 629062)?;
        self.primitive(StrNumber(480), ASSIGN_INT, 629063)?;
        self.primitive(StrNumber(481), ASSIGN_INT, 629064)?;
        self.primitive(StrNumber(482), ASSIGN_INT, 629065)?;
        self.primitive(StrNumber(483), ASSIGN_INT, 629066)?;
        self.primitive(StrNumber(484), ASSIGN_INT, 629067)?;
        self.primitive(StrNumber(485), ASSIGN_INT, 629068)?;
        self.primitive(StrNumber(486), ASSIGN_INT, 629069)?;
        self.primitive(StrNumber(487), ASSIGN_INT, 629070)?;
        self.primitive(StrNumber(488), ASSIGN_INT, 629071)?;
        self.primitive(StrNumber(489), ASSIGN_INT, 629072)?;
        self.primitive(StrNumber(490), ASSIGN_INT, 629073)?;
        self.primitive(StrNumber(491), ASSIGN_INT, 629074)?;
        self.primitive(StrNumber(492), ASSIGN_INT, 629094)?;
        self.primitive(StrNumber(493), ASSIGN_INT, 629075)?;
        self.primitive(StrNumber(494), ASSIGN_INT, 629076)?;
        self.primitive(StrNumber(495), ASSIGN_INT, 629077)?;
        self.primitive(StrNumber(496), ASSIGN_INT, 629078)?;
        self.primitive(StrNumber(497), ASSIGN_INT, 629079)?;
        self.primitive(StrNumber(528), ASSIGN_INT, 629083)?;
        self.primitive(StrNumber(498), ASSIGN_INT, 629080)?;
        self.primitive(StrNumber(499), ASSIGN_INT, 629081)?;
        self.primitive(StrNumber(500), ASSIGN_INT, 629082)?;
        self.primitive(StrNumber(501), ASSIGN_INT, 629083)?;
        self.primitive(StrNumber(502), ASSIGN_INT, 629084)?;
        self.primitive(StrNumber(503), ASSIGN_INT, 629085)?;
        self.primitive(StrNumber(504), ASSIGN_INT, 629086)?;
        self.primitive(StrNumber(505), ASSIGN_INT, 629087)?;
        self.primitive(StrNumber(506), ASSIGN_INT, 629088)?;
        self.primitive(StrNumber(507), ASSIGN_INT, 629089)?;
        self.primitive(StrNumber(508), ASSIGN_INT, 629090)?;
        self.primitive(StrNumber(509), ASSIGN_INT, 629091)?;
        self.primitive(StrNumber(510), ASSIGN_INT, 629092)?;
        self.primitive(StrNumber(511), ASSIGN_INT, 629093)?;
        self.primitive(StrNumber(512), ASSIGN_INT, 629095)?;
        self.primitive(StrNumber(513), ASSIGN_INT, 629096)?;
        self.primitive(StrNumber(514), ASSIGN_INT, 629097)?;
        self.primitive(StrNumber(515), ASSIGN_INT, 629098)?;
        self.primitive(StrNumber(516), ASSIGN_INT, 629099)?;
        self.primitive(StrNumber(517), ASSIGN_INT, 629100)?;
        self.primitive(StrNumber(518), ASSIGN_INT, 629101)?;
        self.primitive(StrNumber(519), ASSIGN_INT, 629102)?;
        self.primitive(StrNumber(520), ASSIGN_INT, 629103)?;
        self.primitive(StrNumber(521), ASSIGN_INT, 629104)?;
        self.primitive(StrNumber(522), ASSIGN_INT, 629105)?;
        self.primitive(StrNumber(523), ASSIGN_INT, 629106)?;
        self.primitive(StrNumber(524), ASSIGN_INT, 629107)?;
        self.primitive(StrNumber(525), ASSIGN_INT, 629108)?;
        self.primitive(StrNumber(526), ASSIGN_INT, 629109)?;
        self.primitive(StrNumber(531), ASSIGN_DIMEN, 629633)?;
        self.primitive(StrNumber(532), ASSIGN_DIMEN, 629634)?;
        self.primitive(StrNumber(533), ASSIGN_DIMEN, 629635)?;
        self.primitive(StrNumber(534), ASSIGN_DIMEN, 629636)?;
        self.primitive(StrNumber(535), ASSIGN_DIMEN, 629637)?;
        self.primitive(StrNumber(536), ASSIGN_DIMEN, 629638)?;
        self.primitive(StrNumber(537), ASSIGN_DIMEN, 629639)?;
        self.primitive(StrNumber(538), ASSIGN_DIMEN, 629640)?;
        self.primitive(StrNumber(539), ASSIGN_DIMEN, 629641)?;
        self.primitive(StrNumber(540), ASSIGN_DIMEN, 629642)?;
        self.primitive(StrNumber(541), ASSIGN_DIMEN, 629643)?;
        self.primitive(StrNumber(542), ASSIGN_DIMEN, 629644)?;
        self.primitive(StrNumber(543), ASSIGN_DIMEN, 629645)?;
        self.primitive(StrNumber(544), ASSIGN_DIMEN, 629646)?;
        self.primitive(StrNumber(545), ASSIGN_DIMEN, 629647)?;
        self.primitive(StrNumber(546), ASSIGN_DIMEN, 629648)?;
        self.primitive(StrNumber(547), ASSIGN_DIMEN, 629649)?;
        self.primitive(StrNumber(548), ASSIGN_DIMEN, 629650)?;
        self.primitive(StrNumber(549), ASSIGN_DIMEN, 629651)?;
        self.primitive(StrNumber(550), ASSIGN_DIMEN, 629652)?;
        self.primitive(StrNumber(551), ASSIGN_DIMEN, 629653)?;
        self.primitive(StrNumber(552), ASSIGN_DIMEN, 629654)?;
        self.primitive(StrNumber(553), ASSIGN_DIMEN, 629655)?;
        self.primitive(StrNumber(554), ASSIGN_DIMEN, 629656)?;
        self.primitive(StrNumber(555), ASSIGN_DIMEN, 629657)?;
        self.primitive(StrNumber(556), ASSIGN_DIMEN, 629658)?;
        self.primitive(StrNumber(557), ASSIGN_DIMEN, 629659)?;
        self.primitive(StrNumber(558), ASSIGN_DIMEN, 629660)?;
        self.primitive(StrNumber(559), ASSIGN_DIMEN, 629661)?;
        self.primitive(StrNumber(560), ASSIGN_DIMEN, 629662)?;
        self.primitive(StrNumber(561), ASSIGN_DIMEN, 629663)?;
        self.primitive(StrNumber(562), ASSIGN_DIMEN, 629664)?;
        self.primitive(StrNumber(563), ASSIGN_DIMEN, 629665)?;
        self.primitive(StrNumber(564), ASSIGN_DIMEN, 629666)?;
        self.primitive(StrNumber(32), EX_SPACE, 0)?;
        self.primitive(StrNumber(47), ITAL_CORR, 0)?;
        self.primitive(StrNumber(576), ACCENT, 0)?;
        self.primitive(StrNumber(577), ADVANCE, 0)?;
        self.primitive(StrNumber(578), AFTER_ASSIGNMENT, 0)?;
        self.primitive(StrNumber(579), AFTER_GROUP, 0)?;
        self.primitive(StrNumber(580), BEGIN_GROUP, 0)?;
        self.primitive(StrNumber(581), CHAR_NUM, 0)?;
        self.primitive(StrNumber(572), CS_NAME, 0)?;
        self.primitive(StrNumber(582), DELIM_NUM, 0)?;
        self.primitive(StrNumber(583), DIVIDE, 0)?;
        self.primitive(StrNumber(573), END_CS_NAME, 0)?;
        self.primitive(StrNumber(584), END_GROUP, 0)?;
        self.equivalents.set_text(Pointer(FROZEN_END_GROUP), StrNumber(584));
        self.equivalents.eqtb[615515] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(585), EXPAND_AFTER, 0)?;
        self.primitive(StrNumber(586), DEF_FONT, 0)?;
        self.primitive(StrNumber(587), LETTERSPACE_FONT, 0)?;
        self.primitive(StrNumber(588), PDF_COPY_FONT, 0)?;
        self.primitive(StrNumber(589), ASSIGN_FONT_DIMEN, 0)?;
        self.primitive(StrNumber(590), HALIGN, 0)?;
        self.primitive(StrNumber(591), HRULE, 0)?;
        self.primitive(StrNumber(592), IGNORE_SPACES, 0)?;
        self.primitive(StrNumber(339), INSERT, 0)?;
        self.primitive(StrNumber(362), MARK, 0)?;
        self.primitive(StrNumber(593), MATH_ACCENT, 0)?;
        self.primitive(StrNumber(594), MATH_CHAR_NUM, 0)?;
        self.primitive(StrNumber(595), MATH_CHOICE, 0)?;
        self.primitive(StrNumber(596), CurCmd(MULTIPLY), 0)?;
        self.primitive(StrNumber(597), NO_ALIGN, 0)?;
        self.primitive(StrNumber(598), NO_BOUNDARY, 0)?;
        self.primitive(StrNumber(599), NO_EXPAND, 0)?;
        self.primitive(StrNumber(569), NO_EXPAND, 1)?;
        self.primitive(StrNumber(344), NON_SCRIPT, 0)?;
        self.primitive(StrNumber(600), OMIT, 0)?;
        self.primitive(StrNumber(601), SET_SHAPE, PAR_SHAPE_LOC)?;
        self.primitive(StrNumber(602), BREAK_PENALTY, 0)?;
        self.primitive(StrNumber(603), SET_PREV_GRAF, 0)?;
        self.primitive(StrNumber(604), RADICAL, 0)?;
        self.primitive(StrNumber(605), READ_TO_CS, 0)?;
        self.primitive(StrNumber(606), RELAX, 256)?;
        self.equivalents.set_text(Pointer(FROZEN_RELAX), StrNumber(606));
        self.equivalents.eqtb[615520] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(607), SET_BOX, 0)?;
        self.primitive(StrNumber(608), THE, 0)?;
        self.primitive(StrNumber(422), TOKS_REGISTER, MEM_BOT)?;
        self.primitive(StrNumber(363), VADJUST, 0)?;
        self.primitive(StrNumber(609), VALIGN, 0)?;
        self.primitive(StrNumber(610), VCENTER, 0)?;
        self.primitive(StrNumber(611), VRULE, 0)?;
        self.primitive(StrNumber(673), PAR_END, 256)?;
        self.input.par_loc = Pointer(self.scanner.cur_val);
        self.input.par_token = (4095 + self.input.par_loc).0;
        self.primitive(StrNumber(705), INPUT, 0)?;
        self.primitive(StrNumber(706), INPUT, 1)?;
        self.primitive(StrNumber(707), TOP_BOT_MARK, TOP_MARK_CODE)?;
        self.primitive(StrNumber(708), TOP_BOT_MARK, FIRST_MARK_CODE)?;
        self.primitive(StrNumber(709), TOP_BOT_MARK, BOT_MARK_CODE)?;
        self.primitive(StrNumber(710), TOP_BOT_MARK, SPLIT_FIRST_MARK_CODE)?;
        self.primitive(StrNumber(711), TOP_BOT_MARK, SPLIT_BOT_MARK_CODE)?;
        self.primitive(StrNumber(529), REGISTER, 0)?;
        self.primitive(StrNumber(566), REGISTER, 1)?;
        self.primitive(StrNumber(407), REGISTER, 2)?;
        self.primitive(StrNumber(408), REGISTER, 3)?;
        self.primitive(StrNumber(744), SET_AUX, HMODE)?;
        self.primitive(StrNumber(745), SET_AUX, VMODE)?;
        self.primitive(StrNumber(746), SET_PAGE_INT, 0)?;
        self.primitive(StrNumber(747), SET_PAGE_INT, 1)?;
        self.primitive(StrNumber(748), SET_BOX_DIMEN, WIDTH_OFFSET)?;
        self.primitive(StrNumber(749), SET_BOX_DIMEN, HEIGHT_OFFSET)?;
        self.primitive(StrNumber(750), SET_BOX_DIMEN, DEPTH_OFFSET)?;
        self.primitive(StrNumber(751), LAST_ITEM, INT_VAL.0)?;
        self.primitive(StrNumber(752), LAST_ITEM, DIMEN_VAL.0)?;
        self.primitive(StrNumber(753), LAST_ITEM, GLUE_VAL.0)?;
        self.primitive(StrNumber(754), LAST_ITEM, INPUT_LINE_NO_CODE)?;
        self.primitive(StrNumber(755), LAST_ITEM, BADNESS_CODE)?;
        self.primitive(StrNumber(756), LAST_ITEM, PDFTEX_VERSION_CODE)?;
        self.primitive(StrNumber(757), LAST_ITEM, PDF_LAST_OBJ_CODE)?;
        self.primitive(StrNumber(758), LAST_ITEM, PDF_LAST_XFORM_CODE)?;
        self.primitive(StrNumber(759), LAST_ITEM, PDF_LAST_XIMAGE_CODE)?;
        self.primitive(StrNumber(760), LAST_ITEM, PDF_LAST_XIMAGE_PAGES_CODE)?;
        self.primitive(StrNumber(761), LAST_ITEM, PDF_LAST_ANNOT_CODE)?;
        self.primitive(StrNumber(762), LAST_ITEM, PDF_LAST_X_POS_CODE)?;
        self.primitive(StrNumber(763), LAST_ITEM, PDF_LAST_Y_POS_CODE)?;
        self.primitive(StrNumber(764), LAST_ITEM, PDF_RETVAL_CODE)?;
        self.primitive(StrNumber(765), LAST_ITEM, PDF_LAST_XIMAGE_COLORDEPTH_CODE)?;
        self.primitive(StrNumber(766), LAST_ITEM, ELAPSED_TIME_CODE)?;
        self.primitive(StrNumber(767), LAST_ITEM, PDF_SHELL_ESCAPE_CODE)?;
        self.primitive(StrNumber(768), LAST_ITEM, RANDOM_SEED_CODE)?;
        self.primitive(StrNumber(769), LAST_ITEM, PDF_LAST_LINK_CODE)?;
        self.primitive(StrNumber(828), CONVERT, NUMBER_CODE)?;
        self.primitive(StrNumber(829), CONVERT, ROMAN_NUMERAL_CODE)?;
        self.primitive(StrNumber(830), CONVERT, STRING_CODE)?;
        self.primitive(StrNumber(831), CONVERT, MEANING_CODE)?;
        self.primitive(StrNumber(832), CONVERT, FONT_NAME_CODE)?;
        self.primitive(StrNumber(833), CONVERT, EXPANDED_CODE)?;
        self.primitive(StrNumber(834), CONVERT, PDFTEX_REVISION_CODE)?;
        self.primitive(StrNumber(835), CONVERT, PDFTEX_BANNER_CODE)?;
        self.primitive(StrNumber(836), CONVERT, PDF_FONT_NAME_CODE)?;
        self.primitive(StrNumber(837), CONVERT, PDF_FONT_OBJNUM_CODE)?;
        self.primitive(StrNumber(838), CONVERT, PDF_FONT_SIZE_CODE)?;
        self.primitive(StrNumber(839), CONVERT, PDF_PAGE_REF_CODE)?;
        self.primitive(StrNumber(840), CONVERT, LEFT_MARGIN_KERN_CODE)?;
        self.primitive(StrNumber(841), CONVERT, RIGHT_MARGIN_KERN_CODE)?;
        self.primitive(StrNumber(842), CONVERT, PDF_XFORM_NAME_CODE)?;
        self.primitive(StrNumber(843), CONVERT, PDF_ESCAPE_STRING_CODE)?;
        self.primitive(StrNumber(844), CONVERT, PDF_ESCAPE_NAME_CODE)?;
        self.primitive(StrNumber(845), CONVERT, PDF_ESCAPE_HEX_CODE)?;
        self.primitive(StrNumber(846), CONVERT, PDF_UNESCAPE_HEX_CODE)?;
        self.primitive(StrNumber(847), CONVERT, PDF_CREATION_DATE_CODE)?;
        self.primitive(StrNumber(848), CONVERT, PDF_FILE_MOD_DATE_CODE)?;
        self.primitive(StrNumber(849), CONVERT, PDF_FILE_SIZE_CODE)?;
        self.primitive(StrNumber(850), CONVERT, PDF_MDFIVE_SUM_CODE)?;
        self.primitive(StrNumber(851), CONVERT, PDF_FILE_DUMP_CODE)?;
        self.primitive(StrNumber(852), CONVERT, PDF_MATCH_CODE)?;
        self.primitive(StrNumber(853), CONVERT, PDF_LAST_MATCH_CODE)?;
        self.primitive(StrNumber(854), CONVERT, PDF_STRCMP_CODE)?;
        self.primitive(StrNumber(855), CONVERT, PDF_COLORSTACK_INIT_CODE)?;
        self.primitive(StrNumber(856), CONVERT, UNIFORM_DEVIATE_CODE)?;
        self.primitive(StrNumber(857), CONVERT, NORMAL_DEVIATE_CODE)?;
        self.primitive(StrNumber(858), CONVERT, JOB_NAME_CODE)?;
        self.primitive(StrNumber(859), CONVERT, PDF_INSERT_HT_CODE)?;
        self.primitive(StrNumber(860), CONVERT, PDF_XIMAGE_BBOX_CODE)?;
        self.primitive(StrNumber(900), IF_TEST, IF_CHAR_CODE)?;
        self.primitive(StrNumber(901), IF_TEST, IF_CAT_CODE)?;
        self.primitive(StrNumber(902), IF_TEST, IF_INT_CODE)?;
        self.primitive(StrNumber(903), IF_TEST, IF_DIM_CODE)?;
        self.primitive(StrNumber(904), IF_TEST, IF_ODD_CODE)?;
        self.primitive(StrNumber(905), IF_TEST, IF_VMODE_CODE)?;
        self.primitive(StrNumber(906), IF_TEST, IF_HMODE_CODE)?;
        self.primitive(StrNumber(907), IF_TEST, IF_MMODE_CODE)?;
        self.primitive(StrNumber(908), IF_TEST, IF_INNER_CODE)?;
        self.primitive(StrNumber(909), IF_TEST, IF_VOID_CODE)?;
        self.primitive(StrNumber(910), IF_TEST, IF_HBOX_CODE)?;
        self.primitive(StrNumber(911), IF_TEST, IF_VBOX_CODE)?;
        self.primitive(StrNumber(912), IF_TEST, IFX_CODE)?;
        self.primitive(StrNumber(913), IF_TEST, IF_EOF_CODE)?;
        self.primitive(StrNumber(914), IF_TEST, IF_TRUE_CODE)?;
        self.primitive(StrNumber(915), IF_TEST, IF_FALSE_CODE)?;
        self.primitive(StrNumber(916), IF_TEST, IF_CASE_CODE)?;
        self.primitive(StrNumber(917), IF_TEST, IF_PDFPRIMITIVE_CODE)?;
        self.primitive(StrNumber(919), FI_OR_ELSE, FI_CODE)?;
        self.equivalents.set_text(Pointer(FROZEN_FI), StrNumber(919));
        self.equivalents.eqtb[615517] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(920), FI_OR_ELSE, OR_CODE)?;
        self.primitive(StrNumber(921), FI_OR_ELSE, ELSE_CODE)?;
        self.primitive(StrNumber(949), SET_FONT, FONT_BASE)?;
        self.equivalents.set_text(Pointer(FROZEN_NULL_FONT), StrNumber(949));
        self.equivalents.eqtb[617625] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(1297), TAB_MARK, SPAN_CODE)?;
        self.primitive(StrNumber(1298), CAR_RET, CR_CODE)?;
        self.equivalents.set_text(Pointer(FROZEN_CR), StrNumber(1298));
        self.equivalents.eqtb[615514] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(1299), CAR_RET, CR_CR_CODE)?;
        self.equivalents.set_text(Pointer(FROZEN_END_TEMPLATE), StrNumber(1300));
        self.equivalents.set_text(Pointer(FROZEN_ENDV), StrNumber(1300));
        self.equivalents.set_eq_type(FROZEN_ENDV, ENDV);
        self.equivalents.set_equiv(FROZEN_ENDV, 4999988);
        self.equivalents.set_eq_level(FROZEN_ENDV, LEVEL_ONE);
        self.equivalents.eqtb[615518] = self.equivalents.eqtb[615519];
        self.equivalents.set_eq_type(FROZEN_END_TEMPLATE, END_TEMPLATE);
        self.primitive(StrNumber(1375), SET_PAGE_DIMEN, 0)?;
        self.primitive(StrNumber(1376), SET_PAGE_DIMEN, 1)?;
        self.primitive(StrNumber(1377), SET_PAGE_DIMEN, 2)?;
        self.primitive(StrNumber(1378), SET_PAGE_DIMEN, 3)?;
        self.primitive(StrNumber(1379), SET_PAGE_DIMEN, 4)?;
        self.primitive(StrNumber(1380), SET_PAGE_DIMEN, 5)?;
        self.primitive(StrNumber(1381), SET_PAGE_DIMEN, 6)?;
        self.primitive(StrNumber(1382), SET_PAGE_DIMEN, 7)?;
        self.primitive(StrNumber(352), STOP, 0)?;
        self.primitive(StrNumber(1429), STOP, 1)?;
        self.primitive(StrNumber(1430), HSKIP, SKIP_CODE)?;
        self.primitive(StrNumber(1431), HSKIP, FIL_CODE)?;
        self.primitive(StrNumber(1432), HSKIP, FILL_CODE)?;
        self.primitive(StrNumber(1433), HSKIP, SS_CODE)?;
        self.primitive(StrNumber(1434), HSKIP, FIL_NEG_CODE)?;
        self.primitive(StrNumber(1435), VSKIP, SKIP_CODE)?;
        self.primitive(StrNumber(1436), VSKIP, FIL_CODE)?;
        self.primitive(StrNumber(1437), VSKIP, FILL_CODE)?;
        self.primitive(StrNumber(1438), VSKIP, SS_CODE)?;
        self.primitive(StrNumber(1439), VSKIP, FIL_NEG_CODE)?;
        self.primitive(StrNumber(345), MSKIP, MSKIP_CODE)?;
        self.primitive(StrNumber(324), KERN, EXPLICIT)?;
        self.primitive(StrNumber(351), MKERN, MU_GLUE)?;
        self.primitive(StrNumber(1457), HMOVE, 1)?;
        self.primitive(StrNumber(1458), HMOVE, 0)?;
        self.primitive(StrNumber(1459), VMOVE, 1)?;
        self.primitive(StrNumber(1460), VMOVE, 0)?;
        self.primitive(StrNumber(424), MAKE_BOX, BOX_CODE)?;
        self.primitive(StrNumber(1461), MAKE_BOX, COPY_CODE)?;
        self.primitive(StrNumber(1462), MAKE_BOX, LAST_BOX_CODE)?;
        self.primitive(StrNumber(1370), MAKE_BOX, VSPLIT_CODE)?;
        self.primitive(StrNumber(1463), MAKE_BOX, VTOP_CODE)?;
        self.primitive(StrNumber(1372), MAKE_BOX, 5)?;
        self.primitive(StrNumber(1464), MAKE_BOX, 108)?;
        self.primitive(StrNumber(1465), LEADER_SHIP, 99)?;
        self.primitive(StrNumber(1466), LEADER_SHIP, A_LEADERS)?;
        self.primitive(StrNumber(1467), LEADER_SHIP, C_LEADERS)?;
        self.primitive(StrNumber(1468), LEADER_SHIP, X_LEADERS)?;
        self.primitive(StrNumber(1484), START_PAR, 1)?;
        self.primitive(StrNumber(1485), START_PAR, 0)?;
        self.primitive(StrNumber(1486), START_PAR, 2)?;
        self.primitive(StrNumber(1496), REMOVE_ITEM, PENALTY_NODE.0)?;
        self.primitive(StrNumber(1497), REMOVE_ITEM, KERN_NODE.0)?;
        self.primitive(StrNumber(1498), REMOVE_ITEM, GLUE_NODE.0)?;
        self.primitive(StrNumber(1499), UN_HBOX, BOX_CODE)?;
        self.primitive(StrNumber(1500), UN_HBOX, COPY_CODE)?;
        self.primitive(StrNumber(1501), UN_VBOX, BOX_CODE)?;
        self.primitive(StrNumber(1502), UN_VBOX, COPY_CODE)?;
        self.primitive(StrNumber(45), DISCRETIONARY, 1)?;
        self.primitive(StrNumber(360), DISCRETIONARY, 0)?;
        self.primitive(StrNumber(1533), EQ_NO, 0)?;
        self.primitive(StrNumber(1534), EQ_NO, 1)?;
        self.primitive(StrNumber(1264), MATH_COMP, ORD_NOAD.0)?;
        self.primitive(StrNumber(1265), MATH_COMP, OP_NOAD.0)?;
        self.primitive(StrNumber(1266), MATH_COMP, BIN_NOAD.0)?;
        self.primitive(StrNumber(1267), MATH_COMP, REL_NOAD.0)?;
        self.primitive(StrNumber(1268), MATH_COMP, OPEN_NOAD.0)?;
        self.primitive(StrNumber(1269), MATH_COMP, CLOSE_NOAD.0)?;
        self.primitive(StrNumber(1270), MATH_COMP, PUNCT_NOAD.0)?;
        self.primitive(StrNumber(1271), MATH_COMP, INNER_NOAD.0)?;
        self.primitive(StrNumber(1273), MATH_COMP, UNDER_NOAD.0)?;
        self.primitive(StrNumber(1272), MATH_COMP, OVER_NOAD.0)?;
        self.primitive(StrNumber(1535), LIMIT_SWITCH, NORMAL)?;
        self.primitive(StrNumber(1277), LIMIT_SWITCH, LIMITS)?;
        self.primitive(StrNumber(1278), LIMIT_SWITCH, NO_LIMITS)?;
        self.primitive(StrNumber(1259), MATH_STYLE, DISPLAY_STYLE)?;
        self.primitive(StrNumber(1260), MATH_STYLE, TEXT_STYLE.0)?;
        self.primitive(StrNumber(1261), MATH_STYLE, SCRIPT_STYLE.0)?;
        self.primitive(StrNumber(1262), MATH_STYLE, SCRIPT_SCRIPT_STYLE)?;
        self.primitive(StrNumber(1553), ABOVE, ABOVE_CODE)?;
        self.primitive(StrNumber(1554), ABOVE, OVER_CODE)?;
        self.primitive(StrNumber(1555), ABOVE, ATOP_CODE)?;
        self.primitive(StrNumber(1556), ABOVE, 3)?;
        self.primitive(StrNumber(1557), ABOVE, 4)?;
        self.primitive(StrNumber(1558), ABOVE, 5)?;
        self.primitive(StrNumber(1274), LEFT_RIGHT, LEFT_NOAD.0)?;
        self.primitive(StrNumber(1275), LEFT_RIGHT, RIGHT_NOAD.0)?;
        self.equivalents.set_text(Pointer(FROZEN_RIGHT), StrNumber(1275));
        self.equivalents.eqtb[615516] = self
            .equivalents
            .eqtb[(self.scanner.cur_val - 1) as usize];
        self.primitive(StrNumber(1578), PREFIX, 1)?;
        self.primitive(StrNumber(1579), PREFIX, 2)?;
        self.primitive(StrNumber(1580), PREFIX, 4)?;
        self.primitive(StrNumber(1581), DEF, 0)?;
        self.primitive(StrNumber(1582), DEF, 1)?;
        self.primitive(StrNumber(1583), DEF, 2)?;
        self.primitive(StrNumber(1584), DEF, 3)?;
        self.primitive(StrNumber(1601), LET, NORMAL)?;
        self.primitive(StrNumber(1602), LET, 1)?;
        self.primitive(StrNumber(1603), SHORTHAND_DEF, CHAR_DEF_CODE)?;
        self.primitive(StrNumber(1604), SHORTHAND_DEF, MATH_CHAR_DEF_CODE)?;
        self.primitive(StrNumber(1605), SHORTHAND_DEF, COUNT_DEF_CODE)?;
        self.primitive(StrNumber(1606), SHORTHAND_DEF, DIMEN_DEF_CODE)?;
        self.primitive(StrNumber(1607), SHORTHAND_DEF, SKIP_DEF_CODE)?;
        self.primitive(StrNumber(1608), SHORTHAND_DEF, MU_SKIP_DEF_CODE)?;
        self.primitive(StrNumber(1609), SHORTHAND_DEF, TOKS_DEF_CODE)?;
        self.primitive(StrNumber(430), DEF_CODE, CAT_CODE_BASE)?;
        self.primitive(StrNumber(434), DEF_CODE, MATH_CODE_BASE)?;
        self.primitive(StrNumber(431), DEF_CODE, LC_CODE_BASE)?;
        self.primitive(StrNumber(432), DEF_CODE, UC_CODE_BASE)?;
        self.primitive(StrNumber(433), DEF_CODE, SF_CODE_BASE)?;
        self.primitive(StrNumber(530), DEF_CODE, DEL_CODE_BASE)?;
        self.primitive(StrNumber(427), DEF_FAMILY, MATH_FONT_BASE)?;
        self.primitive(StrNumber(428), DEF_FAMILY, 627706)?;
        self.primitive(StrNumber(429), DEF_FAMILY, 627722)?;
        self.primitive(StrNumber(1344), HYPH_DATA, 0)?;
        self.primitive(StrNumber(1356), HYPH_DATA, 1)?;
        self.primitive(StrNumber(1627), ASSIGN_FONT_INT, 0)?;
        self.primitive(StrNumber(1628), ASSIGN_FONT_INT, 1)?;
        self.primitive(StrNumber(1629), ASSIGN_FONT_INT, 2)?;
        self.primitive(StrNumber(1630), ASSIGN_FONT_INT, 3)?;
        self.primitive(StrNumber(1631), ASSIGN_FONT_INT, 4)?;
        self.primitive(StrNumber(1632), ASSIGN_FONT_INT, 5)?;
        self.primitive(StrNumber(1633), ASSIGN_FONT_INT, 7)?;
        self.primitive(StrNumber(1634), ASSIGN_FONT_INT, 8)?;
        self.primitive(StrNumber(1635), ASSIGN_FONT_INT, 9)?;
        self.primitive(StrNumber(1636), ASSIGN_FONT_INT, 10)?;
        self.primitive(StrNumber(1637), ASSIGN_FONT_INT, 11)?;
        self.primitive(StrNumber(1638), ASSIGN_FONT_INT, 6)?;
        self.primitive(StrNumber(276), SET_INTERACTION, BATCH_MODE.0)?;
        self.primitive(StrNumber(277), SET_INTERACTION, NONSTOP_MODE.0)?;
        self.primitive(StrNumber(278), SET_INTERACTION, SCROLL_MODE.0)?;
        self.primitive(StrNumber(1646), SET_INTERACTION, ERROR_STOP_MODE.0)?;
        self.primitive(StrNumber(1647), IN_STREAM, 1)?;
        self.primitive(StrNumber(1648), IN_STREAM, 0)?;
        self.primitive(StrNumber(1649), MESSAGE, 0)?;
        self.primitive(StrNumber(1650), MESSAGE, 1)?;
        self.primitive(StrNumber(1656), CASE_SHIFT, LC_CODE_BASE)?;
        self.primitive(StrNumber(1657), CASE_SHIFT, UC_CODE_BASE)?;
        self.primitive(StrNumber(1658), XRAY, SHOW_CODE)?;
        self.primitive(StrNumber(1659), XRAY, SHOW_BOX_CODE)?;
        self.primitive(StrNumber(1660), XRAY, SHOW_THE_CODE)?;
        self.primitive(StrNumber(1661), XRAY, SHOW_LISTS_CODE)?;
        self.primitive(StrNumber(1705), EXTENSION, OPEN_NODE)?;
        self.primitive(StrNumber(670), EXTENSION, WRITE_NODE)?;
        self.printer.write_loc = Pointer(self.scanner.cur_val);
        self.primitive(StrNumber(1706), EXTENSION, CLOSE_NODE)?;
        self.primitive(StrNumber(1707), EXTENSION, SPECIAL_NODE)?;
        self.primitive(StrNumber(1708), EXTENSION, IMMEDIATE_CODE)?;
        self.primitive(StrNumber(1709), EXTENSION, SET_LANGUAGE_CODE)?;
        self.primitive(StrNumber(1710), EXTENSION, 7)?;
        self.primitive(StrNumber(1121), EXTENSION, 40)?;
        self.primitive(StrNumber(1711), EXTENSION, 41)?;
        self.primitive(StrNumber(1712), EXTENSION, 42)?;
        self.primitive(StrNumber(1713), EXTENSION, 43)?;
        self.primitive(StrNumber(1714), EXTENSION, 9)?;
        self.primitive(StrNumber(1715), EXTENSION, 10)?;
        self.primitive(StrNumber(1716), EXTENSION, 11)?;
        self.primitive(StrNumber(1717), EXTENSION, 12)?;
        self.primitive(StrNumber(1718), EXTENSION, 13)?;
        self.primitive(StrNumber(1719), EXTENSION, 14)?;
        self.primitive(StrNumber(1720), EXTENSION, 15)?;
        self.primitive(StrNumber(1721), EXTENSION, 16)?;
        self.primitive(StrNumber(1722), EXTENSION, 17)?;
        self.primitive(StrNumber(1723), EXTENSION, 18)?;
        self.primitive(StrNumber(1724), EXTENSION, 19)?;
        self.primitive(StrNumber(1725), EXTENSION, 20)?;
        self.primitive(StrNumber(1726), EXTENSION, 21)?;
        self.primitive(StrNumber(1727), EXTENSION, 22)?;
        self.primitive(StrNumber(1728), EXTENSION, 23)?;
        self.primitive(StrNumber(1729), EXTENSION, 36)?;
        self.primitive(StrNumber(1730), EXTENSION, 37)?;
        self.primitive(StrNumber(1731), EXTENSION, 38)?;
        self.primitive(StrNumber(1732), EXTENSION, 24)?;
        self.primitive(StrNumber(1733), EXTENSION, 25)?;
        self.primitive(StrNumber(1734), EXTENSION, 26)?;
        self.primitive(StrNumber(1735), EXTENSION, 28)?;
        self.primitive(StrNumber(1736), EXTENSION, 27)?;
        self.primitive(StrNumber(1737), EXTENSION, 29)?;
        self.primitive(StrNumber(1738), EXTENSION, 30)?;
        self.primitive(StrNumber(1739), EXTENSION, 31)?;
        self.primitive(StrNumber(1740), EXTENSION, 32)?;
        self.primitive(StrNumber(1741), EXTENSION, 33)?;
        self.primitive(StrNumber(1742), EXTENSION, 35)?;
        self.primitive(StrNumber(1743), EXTENSION, 34)?;
        self.primitive(StrNumber(1744), EXTENSION, 39)?;
        self.primitive(StrNumber(1745), EXTENSION, 44)?;
        self.primitive(StrNumber(1746), EXTENSION, 45)?;
        self.primitive(StrNumber(1747), EXTENSION, 46)?;
        self.primitive(StrNumber(1748), EXTENSION, 47)?;
        self.primitive(StrNumber(1749), EXTENSION, 48)?;
        self.primitive(StrNumber(1750), EXTENSION, 49)?;
        self.primitive(StrNumber(1751), EXTENSION, 50)?;
        self.equivalents.no_new_control_sequence = true;
        Ok(())
    }

    /// Now this is really it: TeX starts and ends here.
    ///
    /// The initial test involving [`ready_already`] should be deleted if the
    /// Pascal runtime system is smart enough to detect such a “mistake.”
    ///
    /// §1519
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
                    if 630722 > 268435455 {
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
                        .write_text(b"This is pdfTeX, Version 3.141592653");
                    self.printer.term_out.write_text(b"-2.6");
                    self.printer.term_out.write_text(b"-1.40.29");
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
                    self.etex.grp_stack[0] = 0;
                    self.etex.if_stack[0] = Pointer(0);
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
                    if self.input.buffer[self.input.loc() as usize] as i32 == 42
                        && self.job.format_ident == 1674
                    {
                        self.equivalents.no_new_control_sequence = false;
                        self.primitive(StrNumber(1947), LAST_ITEM, LAST_NODE_TYPE_CODE)?;
                        self.primitive(StrNumber(1948), LAST_ITEM, ETEX_VERSION_CODE)?;
                        self.primitive(StrNumber(861), CONVERT, ETEX_REVISION_CODE)?;
                        self.primitive(StrNumber(1950), ASSIGN_TOKS, EVERY_EOF_LOC)?;
                        self.primitive(StrNumber(1951), ASSIGN_INT, 629110)?;
                        self.primitive(StrNumber(1952), ASSIGN_INT, 629111)?;
                        self.primitive(StrNumber(1953), ASSIGN_INT, 629112)?;
                        self.primitive(StrNumber(1954), ASSIGN_INT, 629113)?;
                        self.primitive(StrNumber(1955), ASSIGN_INT, 629114)?;
                        self.primitive(StrNumber(1956), ASSIGN_INT, 629115)?;
                        self.primitive(StrNumber(1957), ASSIGN_INT, 629116)?;
                        self.primitive(StrNumber(1958), ASSIGN_INT, 629117)?;
                        self.primitive(StrNumber(1959), ASSIGN_INT, 629118)?;
                        self.primitive(StrNumber(1960), ASSIGN_INT, 629119)?;
                        self.primitive(
                            StrNumber(1974),
                            LAST_ITEM,
                            CURRENT_GROUP_LEVEL_CODE,
                        )?;
                        self.primitive(
                            StrNumber(1975),
                            LAST_ITEM,
                            CURRENT_GROUP_TYPE_CODE,
                        )?;
                        self.primitive(
                            StrNumber(1976),
                            LAST_ITEM,
                            CURRENT_IF_LEVEL_CODE,
                        )?;
                        self.primitive(
                            StrNumber(1977),
                            LAST_ITEM,
                            CURRENT_IF_TYPE_CODE,
                        )?;
                        self.primitive(
                            StrNumber(1978),
                            LAST_ITEM,
                            CURRENT_IF_BRANCH_CODE,
                        )?;
                        self.primitive(StrNumber(1979), LAST_ITEM, FONT_CHAR_WD_CODE)?;
                        self.primitive(StrNumber(1980), LAST_ITEM, FONT_CHAR_HT_CODE)?;
                        self.primitive(StrNumber(1981), LAST_ITEM, FONT_CHAR_DP_CODE)?;
                        self.primitive(StrNumber(1982), LAST_ITEM, FONT_CHAR_IC_CODE)?;
                        self.primitive(
                            StrNumber(1983),
                            LAST_ITEM,
                            PAR_SHAPE_LENGTH_CODE,
                        )?;
                        self.primitive(
                            StrNumber(1984),
                            LAST_ITEM,
                            PAR_SHAPE_INDENT_CODE,
                        )?;
                        self.primitive(
                            StrNumber(1985),
                            LAST_ITEM,
                            PAR_SHAPE_DIMEN_CODE,
                        )?;
                        self.primitive(StrNumber(1986), XRAY, SHOW_GROUPS)?;
                        self.primitive(StrNumber(1988), XRAY, SHOW_TOKENS)?;
                        self.primitive(StrNumber(1989), THE, 1)?;
                        self.primitive(StrNumber(1990), THE, SHOW_TOKENS)?;
                        self.primitive(StrNumber(1991), XRAY, SHOW_IFS)?;
                        self.primitive(StrNumber(1995), SET_PAGE_INT, 2)?;
                        self.primitive(StrNumber(1276), LEFT_RIGHT, 1)?;
                        self.primitive(StrNumber(1999), ASSIGN_INT, 629120)?;
                        self.primitive(StrNumber(2000), VALIGN, BEGIN_L_CODE)?;
                        self.primitive(StrNumber(2001), VALIGN, END_L_CODE)?;
                        self.primitive(StrNumber(2002), VALIGN, BEGIN_R_CODE)?;
                        self.primitive(StrNumber(2003), VALIGN, END_R_CODE)?;
                        self.primitive(StrNumber(2012), INPUT, 2)?;
                        self.primitive(StrNumber(2014), READ_TO_CS, 1)?;
                        self.primitive(StrNumber(918), EXPAND_AFTER, 1)?;
                        self.primitive(StrNumber(2015), IF_TEST, IF_DEF_CODE)?;
                        self.primitive(StrNumber(2016), IF_TEST, IF_CS_CODE)?;
                        self.primitive(StrNumber(2017), IF_TEST, IF_FONT_CHAR_CODE)?;
                        self.primitive(StrNumber(2018), IF_TEST, IF_IN_CSNAME_CODE)?;
                        self.primitive(StrNumber(2019), IF_TEST, IF_PDFABS_NUM_CODE)?;
                        self.primitive(StrNumber(2020), IF_TEST, IF_PDFABS_DIM_CODE)?;
                        self.primitive(StrNumber(1592), PREFIX, 8)?;
                        self.primitive(StrNumber(2026), LAST_ITEM, 39)?;
                        self.primitive(StrNumber(2027), LAST_ITEM, 40)?;
                        self.primitive(StrNumber(2028), LAST_ITEM, 41)?;
                        self.primitive(StrNumber(2029), LAST_ITEM, 42)?;
                        self.primitive(
                            StrNumber(2034),
                            LAST_ITEM,
                            GLUE_STRETCH_ORDER_CODE,
                        )?;
                        self.primitive(
                            StrNumber(2035),
                            LAST_ITEM,
                            GLUE_SHRINK_ORDER_CODE,
                        )?;
                        self.primitive(StrNumber(2036), LAST_ITEM, GLUE_STRETCH_CODE)?;
                        self.primitive(StrNumber(2037), LAST_ITEM, GLUE_SHRINK_CODE)?;
                        self.primitive(StrNumber(2038), LAST_ITEM, MU_TO_GLUE_CODE)?;
                        self.primitive(StrNumber(2039), LAST_ITEM, GLUE_TO_MU_CODE)?;
                        self.primitive(StrNumber(2040), MARK, 5)?;
                        self.primitive(StrNumber(2041), TOP_BOT_MARK, 5)?;
                        self.primitive(StrNumber(2042), TOP_BOT_MARK, 6)?;
                        self.primitive(StrNumber(2043), TOP_BOT_MARK, 7)?;
                        self.primitive(StrNumber(2044), TOP_BOT_MARK, 8)?;
                        self.primitive(StrNumber(2045), TOP_BOT_MARK, 9)?;
                        self.primitive(StrNumber(2049), UN_VBOX, LAST_BOX_CODE)?;
                        self.primitive(StrNumber(2050), UN_VBOX, VSPLIT_CODE)?;
                        self.primitive(
                            StrNumber(2051),
                            SET_SHAPE,
                            INTER_LINE_PENALTIES_LOC,
                        )?;
                        self.primitive(StrNumber(2052), SET_SHAPE, CLUB_PENALTIES_LOC)?;
                        self.primitive(StrNumber(2053), SET_SHAPE, WIDOW_PENALTIES_LOC)?;
                        self.primitive(
                            StrNumber(2054),
                            SET_SHAPE,
                            DISPLAY_WIDOW_PENALTIES_LOC,
                        )?;
                        self.input.set_loc(self.input.loc() + 1);
                        self.etex.etex_mode = 1;
                        self.etex.max_reg_num = 32767;
                        self.etex.max_reg_help_line = StrNumber(2046);
                    }
                    if !self.equivalents.no_new_control_sequence {
                        self.equivalents.no_new_control_sequence = true;
                    } else if self.job.format_ident == 0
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
                    if self.pdf_page.pdf_output_option != 0 {
                        self.equivalents.set_pdf_output(self.pdf_page.pdf_output_value);
                    }
                    if self.pdf_page.pdf_draftmode_option != 0 {
                        self.equivalents
                            .set_pdf_draftmode(self.pdf_page.pdf_draftmode_value);
                    }
                    self.pdf_init_map_file();
                    if self.etex.etex_ex() {
                        self.printer.term_out.write_text(b"entering extended mode");
                        self.printer.term_out.write_ln();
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
                    self.random.random_seed = Scaled(
                        self.pdf_output.microseconds * 1000
                            + self.pdf_output.epochseconds % 1000000,
                    );
                    self.random.init_randoms(self.random.random_seed.0);
                    self.math.magic_offset = (self.strings.str_start[1291] - 144).0;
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
