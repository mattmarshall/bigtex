//! Building token lists.
//!
//! Methods of [`Tex`]:
//!
//! - [`str_toks`](crate::Tex::str_toks): Converts `str_pool[b..pool_ptr-1]` to a token list.
//! - [`the_toks`](crate::Tex::the_toks): The main reason for wanting `str_toks` is the next function, `the_toks`, which has similar input/output characteristics.
//! - [`ins_the_toks`](crate::Tex::ins_the_toks): Here’s part of the `expand` subroutine that we are now ready to complete:
//! - [`conv_toks`](crate::Tex::conv_toks): The procedure `conv_toks` uses `str_toks` to insert the token list for `convert` functions into the scanner; ‘`\outer`’ control sequences are allowed to follow ‘`\string`’ and ‘`\meaning`’.
//! - [`scan_toks`](crate::Tex::scan_toks): Now we can’t postpone the difficulties any longer; we must bravely tackle `scan_toks`.
//! - [`read_toks`](crate::Tex::read_toks): The `read_toks` procedure constructs a token list like that for any macro definition, and makes `cur_val` point to it.
//!
//! # Building token lists
//!
//! Part 27 of the book, §496 to §518.
//!
//! ## §500
//!
//! The primitives `\number`, `\romannumeral`, `\string`, `\meaning`,
//! `\fontname`, and `\jobname` are defined as follows.
//!
//! e-TeX adds `\eTeXrevision` such that [`job_name_code`] remains last.
//!
//! pdfTeX adds `\pdftexrevision`, `\pdftexbanner`, `\pdffontname`,
//! `\pdffontobjnum`, `\pdffontsize`, and `\pdfpageref` such that
//! [`job_name_code`] remains last.
//!
//! ## §510
//!
//! Here we insert an entire token list created by [`the_toks`] without
//! expanding it further.
//!
//! ## §512
//!
//! Another way to create a token list is via the `\read` command. The
//! sixteen files potentially usable for reading appear in the following
//! global variables. The value of `read_open[n]` will be [`closed`] if
//! stream number `n` has not been opened or if it has been fully read;
//! [`just_open`] if an `\openin` but not a `\read` has been done;
//! and [`normal`] if it is open and ready to read the next line.
//!
//! ## §516
//!
//! Here we input on-line into the [`buffer`] array, prompting the user explicitly
//! if `n>=0`.  The value of `n` is set negative so that additional prompts
//! will not be given in the case of multi-line input.
//!
//! ## §517
//!
//! The first line of a file must be treated specially, since [`input_ln`]
//! must be told not to start with `get`.
//!
//! ## §518
//!
//! An empty line is appended at the end of a [`read_file`].
//!
//! [`buffer`]: field@crate::input::Input::buffer
//! [`closed`]: crate::input::toks::CLOSED
//! [`input_ln`]: crate::Tex::input_ln
//! [`job_name_code`]: crate::input::toks::JOB_NAME_CODE
//! [`just_open`]: crate::input::toks::JUST_OPEN
//! [`normal`]: crate::memory::nodes::NORMAL
//! [`read_file`]: field@crate::input::Input::read_file
//! [`the_toks`]: crate::Tex::the_toks

use crate::Tex;
use crate::config::{FONT_BASE, POOL_SIZE};
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber};
use crate::arith::Scaled;
use crate::print::{NEW_STRING, Selector};
use crate::errors::{ERROR_STOP_MODE, Exit, NONSTOP_MODE};
use crate::memory::Pointer;
use crate::memory::nodes::{GLUE_NODE, HLIST_NODE, MARGIN_KERN_NODE, NORMAL};
use crate::memory::tokens::{
    END_MATCH_TOKEN, LEFT_BRACE_LIMIT, MATCH_TOKEN, OTHER_TOKEN, PROTECTED_TOKEN, RIGHT_BRACE_LIMIT,
    SPACE_TOKEN,
};
use crate::commands::{CALL, MAC_PARAM, MAX_COMMAND, RELAX, RIGHT_BRACE, THE};
use crate::input::{ABSORBING, DEFINING, INSERTED, NEW_LINE, ScannerStatus};
use crate::input::files::a_close;
use crate::input::lexer::NO_EXPAND_FLAG;
use crate::input::scan::{
    CurValLevel, DIMEN_VAL, GLUE_VAL, IDENT_VAL, INT_VAL, MU_VAL, TOK_VAL, ZERO_TOKEN,
};
use pascal_rt::{odd, take};

/// Not open, or at end of file.
///
/// §512
pub const CLOSED: i32 = 2;

/// Command code for `\eTeXrevision`.
///
/// §500
pub const ETEX_REVISION_CODE: i32 = 5;

/// Command code for `\expanded`.
///
/// §500
pub const EXPANDED_CODE: i32 = 6;

/// Command code for `\fontname`.
///
/// §500
pub const FONT_NAME_CODE: i32 = 4;

/// Command code for `\jobname`.
///
/// §500
pub const JOB_NAME_CODE: i32 = 33;

/// Newly opened, first line not yet read.
///
/// §512
pub const JUST_OPEN: i32 = 1;

/// Command code for `\leftmarginkern`.
///
/// §500
pub const LEFT_MARGIN_KERN_CODE: i32 = 16;

/// Command code for `\meaning`.
///
/// §500
pub const MEANING_CODE: i32 = 3;

/// End of pdfTeX’s command codes.
///
/// §500
pub const NORMAL_DEVIATE_CODE: i32 = 30;

/// Command code for `\number`.
///
/// §500
pub const NUMBER_CODE: i32 = 0;

/// Command code for `\pdftexbanner`.
///
/// §500
pub const PDFTEX_BANNER_CODE: i32 = 8;

/// Command code for `\pdftexrevision`.
///
/// §500
pub const PDFTEX_REVISION_CODE: i32 = 7;

/// Command code for `\pdfcolorstackinit`.
///
/// §500
pub const PDF_COLORSTACK_INIT_CODE: i32 = 19;

/// Command code for `\pdfcreationdate`.
///
/// §500
pub const PDF_CREATION_DATE_CODE: i32 = 22;

/// Command code for `\pdfescapehex`.
///
/// §500
pub const PDF_ESCAPE_HEX_CODE: i32 = 20;

/// Command code for `\pdfescapename`.
///
/// §500
pub const PDF_ESCAPE_NAME_CODE: i32 = 15;

/// Command code for `\pdfescapestring`.
///
/// §500
pub const PDF_ESCAPE_STRING_CODE: i32 = 14;

/// Command code for `\pdffiledump`.
///
/// §500
pub const PDF_FILE_DUMP_CODE: i32 = 26;

/// Command code for `\pdffilemoddate`.
///
/// §500
pub const PDF_FILE_MOD_DATE_CODE: i32 = 23;

/// Command code for `\pdffilesize`.
///
/// §500
pub const PDF_FILE_SIZE_CODE: i32 = 24;

/// Command code for `\pdffontname`.
///
/// §500
pub const PDF_FONT_NAME_CODE: i32 = 9;

/// Command code for `\pdffontobjnum`.
///
/// §500
pub const PDF_FONT_OBJNUM_CODE: i32 = 10;

/// Command code for `\pdffontsize`.
///
/// §500
pub const PDF_FONT_SIZE_CODE: i32 = 11;

/// Command code for `\pdfinsertht`.
///
/// §500
pub const PDF_INSERT_HT_CODE: i32 = 31;

/// Command code for `\pdflastmatch`.
///
/// §500
pub const PDF_LAST_MATCH_CODE: i32 = 28;

/// Command code for `\pdfmatch`.
///
/// §500
pub const PDF_MATCH_CODE: i32 = 27;

/// Command code for `\pdfmdfivesum`.
///
/// §500
pub const PDF_MDFIVE_SUM_CODE: i32 = 25;

/// Command code for `\pdfpageref`.
///
/// §500
pub const PDF_PAGE_REF_CODE: i32 = 12;

/// Command code for `\pdfstrcmp`.
///
/// §500
pub const PDF_STRCMP_CODE: i32 = 18;

/// Command code for `\pdfunescapehex`.
///
/// §500
pub const PDF_UNESCAPE_HEX_CODE: i32 = 21;

/// Command code for `\pdfxformname`.
///
/// §500
pub const PDF_XFORM_NAME_CODE: i32 = 13;

/// Command code for `\pdfximagebbox`.
///
/// §500
pub const PDF_XIMAGE_BBOX_CODE: i32 = 32;

/// Command code for `\rightmarginkern`.
///
/// §500
pub const RIGHT_MARGIN_KERN_CODE: i32 = 17;

/// Command code for `\romannumeral`.
///
/// §500
pub const ROMAN_NUMERAL_CODE: i32 = 1;

/// Command code for `\string`.
///
/// §500
pub const STRING_CODE: i32 = 2;

/// End of pdfTeX’s command codes.
///
/// §500
pub const UNIFORM_DEVIATE_CODE: i32 = 29;

/// # Building token lists
///
/// See [`input::toks`](crate::input::toks).
impl Tex {
    /// Converts `str_pool[b..pool_ptr-1]` to a token list.
    ///
    /// The token lists for macros and for other things like `\mark` and `\output`
    /// and `\write` are produced by a procedure called [`scan_toks`].
    ///
    /// Before we get into the details of [`scan_toks`], let’s consider a much
    /// simpler task, that of converting the current string into a token list.
    /// The `str_toks` function does this; it classifies spaces as type [`spacer`]
    /// and everything else as type [`other_char`].
    ///
    /// The token list created by `str_toks` begins at [`link(temp_head)`] and ends
    /// at the value `p` that is returned. (If `p=temp_head`, the list is empty.)
    ///
    /// §496
    ///
    /// [`link(temp_head)`]: crate::memory::Memory::link
    /// [`other_char`]: crate::commands::OTHER_CHAR
    /// [`scan_toks`]: crate::Tex::scan_toks
    /// [`spacer`]: crate::commands::SPACER
    pub fn str_toks(&mut self, mut b: PoolPointer) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut t: i32 = 0;
        let mut k: PoolPointer = PoolPointer(0);
        if self.strings.pool_ptr + 1 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        p = Pointer(4999996);
        self.memory.set_link(p, Pointer(0));
        k = b;
        while k < self.strings.pool_ptr {
            t = self.strings.str_pool[k.index()] as i32;
            if t == 32 {
                t = SPACE_TOKEN;
            } else {
                t = OTHER_TOKEN + t;
            };
            q = self.memory.avail;
            if q == 0 {
                q = self.get_avail()?;
            } else {
                self.memory.avail = self.memory.link(q);
                self.memory.set_link(q, Pointer(0));
                self.memory.dyn_used += 1;
            };
            self.memory.set_link(p, q);
            self.memory.set_info(q, t);
            p = q;
            k += 1;
        }
        self.strings.pool_ptr = b;
        ret = p;
        Ok(ret)
    }

    /// The main reason for wanting [`str_toks`] is the next function,
    /// `the_toks`, which has similar input/output characteristics.
    ///
    /// This procedure is supposed to scan something like ‘`\skip\count12`’,
    /// i.e., whatever can follow ‘`\the`’, and it constructs a token list
    /// containing something like ‘`-3.0pt minus 0.5fill`’.
    ///
    /// §497
    ///
    /// [`str_toks`]: crate::Tex::str_toks
    pub fn the_toks(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut old_setting: Selector = Selector(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut b: PoolPointer = PoolPointer(0);
        let mut c: i32 = 0;
        if odd(self.input.cur_chr) {
            c = self.input.cur_chr;
            self.scan_general_text()?;
            if c == 1 {
                ret = Pointer(self.scanner.cur_val);
            } else {
                old_setting = self.printer.selector;
                self.printer.selector = NEW_STRING;
                b = self.strings.pool_ptr;
                p = self.get_avail()?;
                self.memory.set_link(p, self.memory.link(Pointer(4999996)));
                self.token_show(p);
                self.memory.flush_list(p);
                self.printer.selector = old_setting;
                ret = self.str_toks(b)?;
            };
            return Ok(ret);
        }
        self.get_x_token()?;
        self.scan_something_internal(TOK_VAL, false)?;
        if self.scanner.cur_val_level >= IDENT_VAL {
            p = Pointer(4999996);
            self.memory.set_link(p, Pointer(0));
            if self.scanner.cur_val_level == IDENT_VAL {
                q = self.get_avail()?;
                self.memory.set_link(p, q);
                self.memory.set_info(q, 4095 + self.scanner.cur_val);
                p = q;
            } else if self.scanner.cur_val != 0 {
                r = self.memory.link(Pointer(self.scanner.cur_val));
                while r != 0 {
                    q = self.memory.avail;
                    if q == 0 {
                        q = self.get_avail()?;
                    } else {
                        self.memory.avail = self.memory.link(q);
                        self.memory.set_link(q, Pointer(0));
                        self.memory.dyn_used += 1;
                    };
                    self.memory.set_link(p, q);
                    self.memory.set_info(q, self.memory.info(r));
                    p = q;
                    r = self.memory.link(r);
                }
            }
            ret = p;
        } else {
            old_setting = self.printer.selector;
            self.printer.selector = NEW_STRING;
            b = self.strings.pool_ptr;
            match self.scanner.cur_val_level {
                INT_VAL => {
                    self.printer
                        .print_int(
                            self.scanner.cur_val,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
                DIMEN_VAL => {
                    self.equivalents
                        .print_scaled(
                            Scaled(self.scanner.cur_val),
                            &mut self.printer,
                            &mut self.strings,
                        );
                    self.printer.print(314, &mut self.equivalents, &mut self.strings);
                }
                GLUE_VAL => {
                    self.print_spec(self.scanner.cur_val, StrNumber(314));
                    self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
                }
                MU_VAL => {
                    self.print_spec(self.scanner.cur_val, StrNumber(346));
                    self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
                }
                _ => {}
            };
            self.printer.selector = old_setting;
            ret = self.str_toks(b)?;
        };
        Ok(ret)
    }

    /// Here’s part of the [`expand`] subroutine that we are now ready to complete:
    ///
    /// §499
    ///
    /// [`expand`]: crate::Tex::expand
    pub fn ins_the_toks(&mut self) -> Result<(), Exit> {
        let t0 = self.the_toks()?;
        self.memory.set_link(Pointer(4999987), t0);
        self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
        Ok(())
    }

    /// The procedure `conv_toks` uses [`str_toks`] to insert the token list
    /// for [`convert`] functions into the scanner; ‘`\outer`’ control sequences
    /// are allowed to follow ‘`\string`’ and ‘`\meaning`’.
    ///
    /// The extra temp string `u` is needed because `pdf_scan_ext_toks` incorporates
    /// any pending string in its output. In order to save such a pending string,
    /// we have to create a temporary string that is destroyed immediately after.
    ///
    /// §502
    ///
    /// [`convert`]: crate::commands::CONVERT
    /// [`str_toks`]: crate::Tex::str_toks
    pub fn conv_toks(&mut self) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut c: i32 = 0;
        let mut save_scanner_status: ScannerStatus = ScannerStatus(0);
        let mut save_def_ref: Pointer = Pointer(0);
        let mut save_warning_index: Pointer = Pointer(0);
        let mut booltemp: bool = false;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut b: PoolPointer = PoolPointer(0);
        let mut s: StrNumber = StrNumber(0);
        let mut t: StrNumber = StrNumber(0);
        let mut u: StrNumber = StrNumber(0);
        c = self.input.cur_chr;
        u = StrNumber(0);
        match c {
            NUMBER_CODE | ROMAN_NUMERAL_CODE => {
                self.scan_int()?;
            }
            STRING_CODE | MEANING_CODE => {
                save_scanner_status = self.input.scanner_status;
                self.input.scanner_status = ScannerStatus(NORMAL);
                self.get_token()?;
                self.input.scanner_status = save_scanner_status;
            }
            FONT_NAME_CODE => {
                self.scan_font_ident()?;
            }
            ETEX_REVISION_CODE => {}
            EXPANDED_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scan_pdf_ext_toks()?;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                self.begin_token_list(self.memory.link(self.input.def_ref), INSERTED)?;
                self.memory.set_link(self.input.def_ref, self.memory.avail);
                self.memory.avail = self.input.def_ref;
                self.memory.dyn_used -= 1;
                self.input.def_ref = save_def_ref;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDFTEX_REVISION_CODE => {}
            PDFTEX_BANNER_CODE => {}
            PDF_FONT_NAME_CODE | PDF_FONT_OBJNUM_CODE | PDF_FONT_SIZE_CODE => {
                self.scan_font_ident()?;
                if self.scanner.cur_val == FONT_BASE {
                    return Err(Exit::PdfError(StrNumber(586), StrNumber(862)));
                }
                if c != PDF_FONT_SIZE_CODE {
                    self.pdf_check_vf_cur_val()?;
                    if !self.fonts.font_used[self.scanner.cur_val as usize] {
                        self.pdf_init_font_cur_val()?;
                    }
                }
            }
            PDF_PAGE_REF_CODE => {
                self.scan_int()?;
                if self.scanner.cur_val <= 0 {
                    return Err(Exit::PdfError(StrNumber(863), StrNumber(864)));
                }
            }
            LEFT_MARGIN_KERN_CODE | RIGHT_MARGIN_KERN_CODE => {
                self.scan_register_num()?;
                if self.scanner.cur_val < 256 {
                    p = self.equivalents.box_(self.scanner.cur_val);
                } else {
                    self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                    if self.etex.cur_ptr == 0 {
                        p = Pointer(0);
                    } else {
                        p = self.memory.sa_ptr(self.etex.cur_ptr);
                    };
                };
                if p == 0 || self.memory.type_(p) != HLIST_NODE {
                    return Err(Exit::PdfError(StrNumber(865), StrNumber(866)));
                }
            }
            PDF_XFORM_NAME_CODE => {
                self.scan_int()?;
                self.pdf_objects.pdf_check_obj(8, self.scanner.cur_val)?;
            }
            PDF_ESCAPE_STRING_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.escapestring(self.strings.str_start[s.index()].0);
                let t0 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t0);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_ESCAPE_NAME_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.escapename(self.strings.str_start[s.index()].0);
                let t1 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t1);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_ESCAPE_HEX_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.escapehex(self.strings.str_start[s.index()].0);
                let t2 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t2);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_UNESCAPE_HEX_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.unescapehex(self.strings.str_start[s.index()].0);
                let t3 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t3);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_CREATION_DATE_CODE => {
                b = self.strings.pool_ptr;
                self.getcreationdate();
                let t4 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t4);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                return Ok(());
            }
            PDF_FILE_MOD_DATE_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.getfilemoddate(s.0);
                let t5 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t5);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_FILE_SIZE_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.getfilesize(s.0);
                let t6 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t6);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_MDFIVE_SUM_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                booltemp = self.scan_keyword(StrNumber(867))?;
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.getmd5sum(s.0, booltemp);
                let t7 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t7);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_FILE_DUMP_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scanner.cur_val = 0;
                if self.scan_keyword(StrNumber(868))? {
                    self.scan_int()?;
                    if self.scanner.cur_val < 0 {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(869, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(870);
                        self.errors.help_line[0] = StrNumber(779);
                        self.int_error(self.scanner.cur_val)?;
                        self.scanner.cur_val = 0;
                    }
                }
                i = self.scanner.cur_val;
                self.scanner.cur_val = 0;
                if self.scan_keyword(StrNumber(871))? {
                    self.scan_int()?;
                    if self.scanner.cur_val < 0 {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(872, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(873);
                        self.errors.help_line[0] = StrNumber(779);
                        self.int_error(self.scanner.cur_val)?;
                        self.scanner.cur_val = 0;
                    }
                }
                j = self.scanner.cur_val;
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.getfiledump(s.0, i, j);
                let t8 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t8);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_MATCH_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                booltemp = self.scan_keyword(StrNumber(874))?;
                i = -1;
                if self.scan_keyword(StrNumber(875))? {
                    self.scan_int()?;
                    i = self.scanner.cur_val;
                }
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.scan_pdf_ext_toks()?;
                t = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                b = self.strings.pool_ptr;
                self.matchstrings(s.0, t.0, i, booltemp);
                let t9 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t9);
                self.strings.flush_str(t);
                self.strings.flush_str(s);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
                return Ok(());
            }
            PDF_LAST_MATCH_CODE => {
                self.scan_int()?;
                if self.scanner.cur_val < 0 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(876, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(877);
                    self.errors.help_line[0] = StrNumber(779);
                    self.int_error(self.scanner.cur_val)?;
                    self.scanner.cur_val = 0;
                }
                b = self.strings.pool_ptr;
                self.getmatch(self.scanner.cur_val);
                let t10 = self.str_toks(b)?;
                self.memory.set_link(Pointer(4999987), t10);
                self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
                return Ok(());
            }
            PDF_STRCMP_CODE => {
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.compare_strings()?;
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                if u != 0 {
                    self.strings.str_ptr -= 1;
                    u = StrNumber(0);
                }
            }
            PDF_COLORSTACK_INIT_CODE => {
                booltemp = self.scan_keyword(StrNumber(878))?;
                if self.scan_keyword(StrNumber(879))? {
                    self.scanner.cur_val = 2;
                } else if self.scan_keyword(StrNumber(878))? {
                    self.scanner.cur_val = 1;
                } else {
                    self.scanner.cur_val = 0;
                };
                save_scanner_status = self.input.scanner_status;
                save_warning_index = self.input.warning_index;
                save_def_ref = self.input.def_ref;
                if self.strings.str_start[self.strings.str_ptr.index()]
                    < self.strings.pool_ptr
                {
                    u = self.strings.make_string()?;
                }
                self.scan_pdf_ext_toks()?;
                s = self.tokens_to_string(self.input.def_ref)?;
                self.memory.delete_token_ref(self.input.def_ref);
                self.input.def_ref = save_def_ref;
                self.input.warning_index = save_warning_index;
                self.input.scanner_status = save_scanner_status;
                self.scanner.cur_val = self
                    .newcolorstack(s.0, self.scanner.cur_val, booltemp);
                self.strings.flush_str(s);
                self.scanner.cur_val_level = INT_VAL;
                if self.scanner.cur_val < 0 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(880, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(881);
                    self.errors.help_line[0] = StrNumber(882);
                    self.error()?;
                    self.scanner.cur_val = 0;
                    if u != 0 {
                        self.strings.str_ptr -= 1;
                        u = StrNumber(0);
                    }
                }
            }
            JOB_NAME_CODE => {
                if self.files.job_name == 0 {
                    self.open_log_file()?;
                }
            }
            UNIFORM_DEVIATE_CODE => {
                self.scan_int()?;
            }
            NORMAL_DEVIATE_CODE => {}
            PDF_INSERT_HT_CODE => {
                self.scan_register_num()?;
            }
            PDF_XIMAGE_BBOX_CODE => {
                self.scan_int()?;
                self.pdf_objects.pdf_check_obj(9, self.scanner.cur_val)?;
                i = self
                    .pdf_objects
                    .obj_ximage_data(self.scanner.cur_val, &self.pdf_memory);
                self.scan_int()?;
                j = self.scanner.cur_val;
                if j < 1 || j > 4 {
                    return Err(Exit::PdfError(StrNumber(860), StrNumber(883)));
                }
            }
            _ => {}
        };
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        b = self.strings.pool_ptr;
        match c {
            NUMBER_CODE => {
                self.printer
                    .print_int(
                        self.scanner.cur_val,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            ROMAN_NUMERAL_CODE => {
                self.printer
                    .print_roman_int(
                        self.scanner.cur_val,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            STRING_CODE => {
                if self.input.cur_cs != 0 {
                    self.equivalents
                        .sprint_cs(
                            self.input.cur_cs,
                            &mut self.printer,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_char(
                            self.input.cur_chr,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            MEANING_CODE => {
                self.print_meaning();
            }
            FONT_NAME_CODE => {
                self.printer
                    .print(
                        self.fonts.font_name[self.scanner.cur_val as usize].0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                if self.fonts.font_size[self.scanner.cur_val as usize]
                    != self.fonts.font_dsize[self.scanner.cur_val as usize]
                {
                    self.printer.print(884, &mut self.equivalents, &mut self.strings);
                    self.equivalents
                        .print_scaled(
                            self.fonts.font_size[self.scanner.cur_val as usize],
                            &mut self.printer,
                            &mut self.strings,
                        );
                    self.printer.print(314, &mut self.equivalents, &mut self.strings);
                }
            }
            ETEX_REVISION_CODE => {
                self.printer.print(256, &mut self.equivalents, &mut self.strings);
            }
            PDFTEX_REVISION_CODE => {
                self.printer.print(257, &mut self.equivalents, &mut self.strings);
            }
            PDFTEX_BANNER_CODE => {
                self.printer
                    .print(
                        self.pdf_ship.pdftex_banner.0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            PDF_FONT_NAME_CODE | PDF_FONT_OBJNUM_CODE => {
                if self.pdf_fonts.pdf_font_num[self.scanner.cur_val as usize] < 0 {
                    self.pdf_objects.ff = -self
                        .pdf_fonts
                        .pdf_font_num[self.scanner.cur_val as usize];
                } else {
                    self.pdf_objects.ff = self.scanner.cur_val;
                };
                if c == PDF_FONT_NAME_CODE {
                    self.printer
                        .print_int(
                            self
                                .pdf_objects
                                .obj_info(
                                    self.pdf_fonts.pdf_font_num[self.pdf_objects.ff as usize],
                                ),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_int(
                            self.pdf_fonts.pdf_font_num[self.pdf_objects.ff as usize],
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            PDF_FONT_SIZE_CODE => {
                self.equivalents
                    .print_scaled(
                        self.fonts.font_size[self.scanner.cur_val as usize],
                        &mut self.printer,
                        &mut self.strings,
                    );
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            }
            PDF_PAGE_REF_CODE => {
                let t11 = self.get_obj(1, self.scanner.cur_val, false)?;
                self.printer.print_int(t11, &mut self.equivalents, &mut self.strings);
            }
            LEFT_MARGIN_KERN_CODE => {
                p = self.memory.list_ptr(p);
                while p != 0
                    && (self.memory.cp_skipable(p)
                        || !self.memory.is_char_node(p)
                            && self.memory.type_(p) == GLUE_NODE
                            && self.memory.subtype(p) == 8)
                {
                    p = self.memory.link(p);
                }
                if p != 0 && !self.memory.is_char_node(p)
                    && self.memory.type_(p) == MARGIN_KERN_NODE
                    && self.memory.subtype(p) == 0
                {
                    self.equivalents
                        .print_scaled(
                            self.memory.width(p),
                            &mut self.printer,
                            &mut self.strings,
                        );
                } else {
                    self.printer.print(48, &mut self.equivalents, &mut self.strings);
                };
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            }
            RIGHT_MARGIN_KERN_CODE => {
                q = self.memory.list_ptr(p);
                p = self.memory.prev_rightmost(q, Pointer(0));
                while p != 0
                    && (self.memory.cp_skipable(p)
                        || !self.memory.is_char_node(p)
                            && self.memory.type_(p) == GLUE_NODE
                            && self.memory.subtype(p) == 9)
                {
                    p = self.memory.prev_rightmost(q, p);
                }
                if p != 0 && !self.memory.is_char_node(p)
                    && self.memory.type_(p) == MARGIN_KERN_NODE
                    && self.memory.subtype(p) == 1
                {
                    self.equivalents
                        .print_scaled(
                            self.memory.width(p),
                            &mut self.printer,
                            &mut self.strings,
                        );
                } else {
                    self.printer.print(48, &mut self.equivalents, &mut self.strings);
                };
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            }
            PDF_XFORM_NAME_CODE => {
                self.printer
                    .print_int(
                        self.pdf_objects.obj_info(self.scanner.cur_val),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            PDF_STRCMP_CODE => {
                self.printer
                    .print_int(
                        self.scanner.cur_val,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            PDF_COLORSTACK_INIT_CODE => {
                self.printer
                    .print_int(
                        self.scanner.cur_val,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            UNIFORM_DEVIATE_CODE => {
                let t12 = self.random.unif_rand(self.scanner.cur_val, &mut self.arith);
                self.printer.print_int(t12, &mut self.equivalents, &mut self.strings);
            }
            NORMAL_DEVIATE_CODE => {
                let t13 = self.norm_rand()?;
                self.printer.print_int(t13, &mut self.equivalents, &mut self.strings);
            }
            PDF_INSERT_HT_CODE => {
                i = self.scanner.cur_val;
                p = Pointer(4999999);
                while i >= self.memory.subtype(self.memory.link(p)) {
                    p = self.memory.link(p);
                }
                if self.memory.subtype(p) == i {
                    self.equivalents
                        .print_scaled(
                            self.memory.height(p),
                            &mut self.printer,
                            &mut self.strings,
                        );
                } else {
                    self.printer.print(48, &mut self.equivalents, &mut self.strings);
                };
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            }
            PDF_XIMAGE_BBOX_CODE => {
                if self.is_pdf_image(i) {
                    match j {
                        1 => {
                            let t14 = Scaled(self.epdf_orig_x(i));
                            self.equivalents
                                .print_scaled(t14, &mut self.printer, &mut self.strings);
                        }
                        2 => {
                            let t15 = Scaled(self.epdf_orig_y(i));
                            self.equivalents
                                .print_scaled(t15, &mut self.printer, &mut self.strings);
                        }
                        3 => {
                            let t16 = Scaled(self.epdf_orig_x(i) + self.image_width(i));
                            self.equivalents
                                .print_scaled(t16, &mut self.printer, &mut self.strings);
                        }
                        4 => {
                            let t17 = Scaled(self.epdf_orig_y(i) + self.image_height(i));
                            self.equivalents
                                .print_scaled(t17, &mut self.printer, &mut self.strings);
                        }
                        _ => {}
                    };
                } else {
                    self.equivalents
                        .print_scaled(Scaled(0), &mut self.printer, &mut self.strings);
                };
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            }
            JOB_NAME_CODE => {
                self.printer
                    .print(
                        self.files.job_name.0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            _ => {}
        };
        self.printer.selector = old_setting;
        let t18 = self.str_toks(b)?;
        self.memory.set_link(Pointer(4999987), t18);
        self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
        Ok(())
    }

    /// Now we can’t postpone the difficulties any longer; we must bravely tackle
    /// `scan_toks`. This function returns a pointer to the tail of a new token
    /// list, and it also makes [`def_ref`] point to the reference count at the
    /// head of that list.
    ///
    /// There are two boolean parameters, `macro_def` and `xpand`. If `macro_def`
    /// is true, the goal is to create the token list for a macro definition;
    /// otherwise the goal is to create the token list for some other TeX primitive: `\mark`, `\output`, `\everypar`, `\lowercase`,
    /// `\uppercase`, `\message`, `\errmessage`, `\write`, or
    /// `\special`. In the latter cases a left brace must be scanned next; this
    /// left brace will not be part of the token list, nor will the matching right
    /// brace that comes at the end. If `xpand` is false, the token list will
    /// simply be copied from the input using [`get_token`]. Otherwise all expandable
    /// tokens will be expanded until unexpandable tokens are left, except that
    /// the results of expanding ‘`\the`’ are not expanded further.
    /// If both `macro_def` and `xpand` are true, the expansion applies
    /// only to the macro body (i.e., to the material following the first
    /// [`left_brace`] character).
    ///
    /// The value of [`cur_cs`] when `scan_toks` begins should be the [`eqtb`]
    /// address of the control sequence to display in “runaway” error
    /// messages.
    ///
    /// §505
    ///
    /// [`cur_cs`]: field@crate::input::Input::cur_cs
    /// [`def_ref`]: field@crate::input::Input::def_ref
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`get_token`]: crate::Tex::get_token
    /// [`left_brace`]: crate::commands::LEFT_BRACE
    pub fn scan_toks(
        &mut self,
        mut macro_def: bool,
        mut xpand: bool,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut t: i32 = 0;
        let mut s: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut unbalance: i32 = 0;
        let mut hash_brace: i32 = 0;
        'l40: {
            if macro_def {
                self.input.scanner_status = DEFINING;
            } else {
                self.input.scanner_status = ABSORBING;
            };
            self.input.warning_index = self.input.cur_cs;
            self.input.def_ref = self.get_avail()?;
            self.memory.set_token_ref_count(self.input.def_ref.0, 0);
            p = self.input.def_ref;
            hash_brace = 0;
            t = ZERO_TOKEN;
            if macro_def {
                'l30: {
                    'l31: loop {
                        'l22_loop: loop {
                            self.get_token()?;
                            if self.input.cur_tok < RIGHT_BRACE_LIMIT {
                                break 'l31;
                            }
                            if self.input.cur_cmd == MAC_PARAM {
                                s = MATCH_TOKEN + self.input.cur_chr;
                                self.get_token()?;
                                if self.input.cur_tok < LEFT_BRACE_LIMIT {
                                    hash_brace = self.input.cur_tok;
                                    q = self.get_avail()?;
                                    self.memory.set_link(p, q);
                                    self.memory.set_info(q, self.input.cur_tok);
                                    p = q;
                                    q = self.get_avail()?;
                                    self.memory.set_link(p, q);
                                    self.memory.set_info(q, END_MATCH_TOKEN);
                                    p = q;
                                    break 'l30;
                                }
                                if t == 3129 {
                                    if self.errors.interaction == ERROR_STOP_MODE {}
                                    self.printer
                                        .print_nl(
                                            StrNumber(264),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print(887, &mut self.equivalents, &mut self.strings);
                                    self.errors.help_ptr = 2;
                                    self.errors.help_line[1] = StrNumber(888);
                                    self.errors.help_line[0] = StrNumber(889);
                                    self.error()?;
                                    continue 'l22_loop;
                                } else {
                                    t += 1;
                                    if self.input.cur_tok != t {
                                        if self.errors.interaction == ERROR_STOP_MODE {}
                                        self.printer
                                            .print_nl(
                                                StrNumber(264),
                                                &mut self.equivalents,
                                                &mut self.strings,
                                            );
                                        self.printer
                                            .print(890, &mut self.equivalents, &mut self.strings);
                                        self.errors.help_ptr = 2;
                                        self.errors.help_line[1] = StrNumber(891);
                                        self.errors.help_line[0] = StrNumber(892);
                                        self.back_error()?;
                                    }
                                    self.input.cur_tok = s;
                                };
                            }
                            q = self.get_avail()?;
                            self.memory.set_link(p, q);
                            self.memory.set_info(q, self.input.cur_tok);
                            p = q;
                            break 'l22_loop;
                        };
                    };
                    q = self.get_avail()?;
                    self.memory.set_link(p, q);
                    self.memory.set_info(q, END_MATCH_TOKEN);
                    p = q;
                    if self.input.cur_cmd == RIGHT_BRACE {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(733, &mut self.equivalents, &mut self.strings);
                        self.input.align_state += 1;
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(885);
                        self.errors.help_line[0] = StrNumber(886);
                        self.error()?;
                        break 'l40;
                    }
                };
            } else {
                self.scan_left_brace()?;
            };
            unbalance = 1;
            loop {
                if xpand {
                    'l32: loop {
                        self.get_next()?;
                        if self.input.cur_cmd >= CALL {
                            if self
                                .memory
                                .info(self.memory.link(Pointer(self.input.cur_chr)))
                                == PROTECTED_TOKEN
                            {
                                self.input.cur_cmd = RELAX;
                                self.input.cur_chr = NO_EXPAND_FLAG;
                            }
                        }
                        if self.input.cur_cmd <= MAX_COMMAND {
                            break 'l32;
                        }
                        if self.input.cur_cmd != THE {
                            self.expand()?;
                        } else {
                            q = self.the_toks()?;
                            if self.memory.link(Pointer(4999996)) != 0 {
                                self.memory.set_link(p, self.memory.link(Pointer(4999996)));
                                p = q;
                            }
                        };
                    };
                    self.x_token()?;
                } else {
                    self.get_token()?;
                };
                if self.input.cur_tok < RIGHT_BRACE_LIMIT {
                    if self.input.cur_cmd < RIGHT_BRACE {
                        unbalance += 1;
                    } else {
                        unbalance -= 1;
                        if unbalance == 0 {
                            break 'l40;
                        }
                    };
                } else if self.input.cur_cmd == MAC_PARAM {
                    if macro_def {
                        s = self.input.cur_tok;
                        if xpand {
                            self.get_x_token()?;
                        } else {
                            self.get_token()?;
                        };
                        if self.input.cur_cmd != MAC_PARAM {
                            if self.input.cur_tok <= ZERO_TOKEN || self.input.cur_tok > t
                            {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.printer
                                    .print_nl(
                                        StrNumber(264),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(893, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .sprint_cs(
                                        self.input.warning_index,
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.errors.help_ptr = 3;
                                self.errors.help_line[2] = StrNumber(894);
                                self.errors.help_line[1] = StrNumber(895);
                                self.errors.help_line[0] = StrNumber(896);
                                self.back_error()?;
                                self.input.cur_tok = s;
                            } else {
                                self.input.cur_tok = 1232 + self.input.cur_chr;
                            };
                        }
                    }
                }
                q = self.get_avail()?;
                self.memory.set_link(p, q);
                self.memory.set_info(q, self.input.cur_tok);
                p = q;
            };
        };
        self.input.scanner_status = ScannerStatus(NORMAL);
        if hash_brace != 0 {
            q = self.get_avail()?;
            self.memory.set_link(p, q);
            self.memory.set_info(q, hash_brace);
            p = q;
        }
        ret = p;
        Ok(ret)
    }

    /// The `read_toks` procedure constructs a token list like that for any
    /// macro definition, and makes [`cur_val`] point to it. Parameter `r` points
    /// to the control sequence that will receive this token list.
    ///
    /// §514
    ///
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    pub fn read_toks(
        &mut self,
        mut n: i32,
        mut r: Pointer,
        mut j: i32,
    ) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut s: i32 = 0;
        let mut m: i32 = 0;
        self.input.scanner_status = DEFINING;
        self.input.warning_index = r;
        self.input.def_ref = self.get_avail()?;
        self.memory.set_token_ref_count(self.input.def_ref.0, 0);
        p = self.input.def_ref;
        q = self.get_avail()?;
        self.memory.set_link(p, q);
        self.memory.set_info(q, END_MATCH_TOKEN);
        p = q;
        if n < 0 || n > 15 {
            m = 16;
        } else {
            m = n;
        };
        s = self.input.align_state;
        self.input.align_state = 1000000;
        loop {
            'l30: {
                self.begin_file_reading()?;
                self.input.set_name(m + 1);
                if self.input.read_open[m as usize] as i32 == CLOSED {
                    if self.errors.interaction > NONSTOP_MODE {
                        if n < 0 {
                            self.printer
                                .print(347, &mut self.equivalents, &mut self.strings);
                            self.term_input()?;
                        } else {
                            self.printer.print_ln();
                            self.equivalents
                                .sprint_cs(r, &mut self.printer, &mut self.strings);
                            self.printer
                                .print(61, &mut self.equivalents, &mut self.strings);
                            self.term_input()?;
                            n = -1;
                        };
                    } else {
                        return Err(Exit::FatalError(StrNumber(897)));
                    };
                } else if self.input.read_open[m as usize] as i32 == JUST_OPEN {
                    if {
                        let mut t0 = take(&mut self.input.read_file[m as usize]);
                        let r1 = self.input_ln(&mut t0, false);
                        self.input.read_file[m as usize] = t0;
                        r1?
                    } {
                        self.input.read_open[m as usize] = NORMAL as u8;
                    } else {
                        let mut t2 = take(&mut self.input.read_file[m as usize]);
                        let r3 = a_close(&mut t2);
                        self.input.read_file[m as usize] = t2;
                        r3;
                        self.input.read_open[m as usize] = CLOSED as u8;
                    };
                } else if !{
                    let mut t4 = take(&mut self.input.read_file[m as usize]);
                    let r5 = self.input_ln(&mut t4, true);
                    self.input.read_file[m as usize] = t4;
                    r5?
                } {
                    let mut t6 = take(&mut self.input.read_file[m as usize]);
                    let r7 = a_close(&mut t6);
                    self.input.read_file[m as usize] = t6;
                    r7;
                    self.input.read_open[m as usize] = CLOSED as u8;
                    if self.input.align_state != 1000000 {
                        self.runaway();
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(264),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(898, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_esc(
                                StrNumber(605),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = StrNumber(899);
                        self.input.align_state = 1000000;
                        self.input.set_limit(0);
                        self.error()?;
                    }
                }
                self.input.set_limit(self.input.last);
                if self.equivalents.end_line_char() < 0
                    || self.equivalents.end_line_char() > 255
                {
                    self.input.set_limit(self.input.limit() - 1);
                } else {
                    self.input.buffer[self.input.limit() as usize] = self
                        .equivalents
                        .end_line_char() as u8;
                };
                self.input.first = self.input.limit() + 1;
                self.input.set_loc(self.input.start());
                self.input.set_state(NEW_LINE);
                if j == 1 {
                    while self.input.loc() <= self.input.limit() {
                        self.input.cur_chr = self.input.buffer[self.input.loc() as usize]
                            as i32;
                        self.input.set_loc(self.input.loc() + 1);
                        if self.input.cur_chr == 32 {
                            self.input.cur_tok = SPACE_TOKEN;
                        } else {
                            self.input.cur_tok = self.input.cur_chr + OTHER_TOKEN;
                        };
                        q = self.get_avail()?;
                        self.memory.set_link(p, q);
                        self.memory.set_info(q, self.input.cur_tok);
                        p = q;
                    }
                    break 'l30;
                }
                loop {
                    self.get_token()?;
                    if self.input.cur_tok == 0 {
                        break 'l30;
                    }
                    if self.input.align_state < 1000000 {
                        loop {
                            self.get_token()?;
                            if self.input.cur_tok == 0 {
                                break;
                            }
                        };
                        self.input.align_state = 1000000;
                        break 'l30;
                    }
                    q = self.get_avail()?;
                    self.memory.set_link(p, q);
                    self.memory.set_info(q, self.input.cur_tok);
                    p = q;
                };
            };
            self.input.end_file_reading(&mut self.etex, &mut self.memory);
            if self.input.align_state == 1000000 {
                break;
            }
        };
        self.scanner.cur_val = self.input.def_ref.0;
        self.input.scanner_status = ScannerStatus(NORMAL);
        self.input.align_state = s;
        Ok(())
    }
}
