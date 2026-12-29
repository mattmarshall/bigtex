//! Part 27: Building token lists
//!
//! # §500
//!
//! The primitives `\number`, `\romannumeral`, `\string`, `\meaning`,
//! `\fontname`, and `\jobname` are defined as follows.
//!
//! e-TeX adds `\eTeXrevision` such that `job_name_code` remains last.
//!
//! pdfTeX adds `\pdftexrevision`, `\pdftexbanner`, `\pdffontname`,
//! `\pdffontobjnum`, `\pdffontsize`, and `\pdfpageref` such that
//! `job_name_code` remains last.
//!
//! # §510
//!
//! Here we insert an entire token list created by `the_toks` without
//! expanding it further.
//!
//! # §512
//!
//! Another way to create a token list is via the `\read` command. The
//! sixteen files potentially usable for reading appear in the following
//! global variables. The value of `read_open[n]` will be `closed` if
//! stream number `n` has not been opened or if it has been fully read;
//! `just_open` if an `\openin` but not a `\read` has been done;
//! and `normal` if it is open and ready to read the next line.
//!
//! # §516
//!
//! Here we input on-line into the `buffer` array, prompting the user explicitly
//! if `n>=0`.  The value of `n` is set negative so that additional prompts
//! will not be given in the case of multi-line input.
//!
//! # §517
//!
//! The first line of a file must be treated specially, since `input_ln`
//! must be told not to start with `get`.
//!
//! # §518
//!
//! An empty line is appended at the end of a `read_file`.
use super::*;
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
impl Tex {
    /// Converts `str_pool[b..pool_ptr-1]` to a token list.
    ///
    /// The token lists for macros and for other things like `\mark` and `\output`
    /// and `\write` are produced by a procedure called `scan_toks`.
    ///
    /// Before we get into the details of `scan_toks`, let’s consider a much
    /// simpler task, that of converting the current string into a token list.
    /// The `str_toks` function does this; it classifies spaces as type `spacer`
    /// and everything else as type `other_char`.
    ///
    /// The token list created by `str_toks` begins at `link(temp_head)` and ends
    /// at the value `p` that is returned. (If `p=temp_head`, the list is empty.)
    ///
    /// §496
    pub fn str_toks(&mut self, mut b: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut t: i32 = 0;
        let mut k: i32 = 0;
        if self.pool_ptr + 1 > POOL_SIZE {
            self.overflow(259, POOL_SIZE - self.init_pool_ptr);
        }
        p = 4999996;
        self.set_link(p, 0);
        k = b;
        while k < self.pool_ptr {
            t = self.str_pool[k as usize] as i32;
            if t == 32 {
                t = SPACE_TOKEN;
            } else {
                t = OTHER_TOKEN + t;
            };
            q = self.avail;
            if q == 0 {
                q = self.get_avail();
            } else {
                self.avail = self.link(q);
                self.set_link(q, 0);
                self.dyn_used += 1;
            };
            self.set_link(p, q);
            self.set_info(q, t);
            p = q;
            k += 1;
        }
        self.pool_ptr = b;
        ret = p;
        ret
    }
    /// The main reason for wanting `str_toks` is the next function,
    /// `the_toks`, which has similar input/output characteristics.
    ///
    /// This procedure is supposed to scan something like ‘`\skip\count12`’,
    /// i.e., whatever can follow ‘`\the`’, and it constructs a token list
    /// containing something like ‘`-3.0pt minus 0.5fill`’.
    ///
    /// §497
    pub fn the_toks(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut old_setting: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        if odd(self.cur_chr) {
            c = self.cur_chr;
            self.scan_general_text();
            if c == 1 {
                ret = self.cur_val;
            } else {
                old_setting = self.selector;
                self.selector = NEW_STRING;
                b = self.pool_ptr;
                p = self.get_avail();
                self.set_link(p, self.link(4999996));
                self.token_show(p);
                self.flush_list(p);
                self.selector = old_setting;
                ret = self.str_toks(b);
            };
            return ret;
        }
        self.get_x_token();
        self.scan_something_internal(TOK_VAL, false);
        if self.cur_val_level >= IDENT_VAL {
            p = 4999996;
            self.set_link(p, 0);
            if self.cur_val_level == IDENT_VAL {
                q = self.get_avail();
                self.set_link(p, q);
                self.set_info(q, 4095 + self.cur_val);
                p = q;
            } else if self.cur_val != 0 {
                r = self.link(self.cur_val);
                while r != 0 {
                    q = self.avail;
                    if q == 0 {
                        q = self.get_avail();
                    } else {
                        self.avail = self.link(q);
                        self.set_link(q, 0);
                        self.dyn_used += 1;
                    };
                    self.set_link(p, q);
                    self.set_info(q, self.info(r));
                    p = q;
                    r = self.link(r);
                }
            }
            ret = p;
        } else {
            old_setting = self.selector;
            self.selector = NEW_STRING;
            b = self.pool_ptr;
            match self.cur_val_level {
                INT_VAL => {
                    self.print_int(self.cur_val);
                }
                DIMEN_VAL => {
                    self.print_scaled(self.cur_val);
                    self.print(314);
                }
                GLUE_VAL => {
                    self.print_spec(self.cur_val, 314);
                    self.delete_glue_ref(self.cur_val);
                }
                MU_VAL => {
                    self.print_spec(self.cur_val, 346);
                    self.delete_glue_ref(self.cur_val);
                }
                _ => {}
            };
            self.selector = old_setting;
            ret = self.str_toks(b);
        };
        ret
    }
    /// Here’s part of the `expand` subroutine that we are now ready to complete:
    ///
    /// §499
    pub fn ins_the_toks(&mut self) {
        let t0 = self.the_toks();
        self.set_link(4999987, t0);
        self.begin_token_list(self.link(4999996), INSERTED);
    }
    /// The procedure `conv_toks` uses `str_toks` to insert the token list
    /// for `convert` functions into the scanner; ‘`\outer`’ control sequences
    /// are allowed to follow ‘`\string`’ and ‘`\meaning`’.
    ///
    /// The extra temp string `u` is needed because `pdf_scan_ext_toks` incorporates
    /// any pending string in its output. In order to save such a pending string,
    /// we have to create a temporary string that is destroyed immediately after.
    ///
    /// §502
    pub fn conv_toks(&mut self) {
        let mut old_setting: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut c: i32 = 0;
        let mut save_scanner_status: i32 = 0;
        let mut save_def_ref: i32 = 0;
        let mut save_warning_index: i32 = 0;
        let mut booltemp: bool = false;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut b: i32 = 0;
        let mut s: i32 = 0;
        let mut t: i32 = 0;
        let mut u: i32 = 0;
        c = self.cur_chr;
        u = 0;
        match c {
            NUMBER_CODE | ROMAN_NUMERAL_CODE => {
                self.scan_int();
            }
            STRING_CODE | MEANING_CODE => {
                save_scanner_status = self.scanner_status;
                self.scanner_status = NORMAL;
                self.get_token();
                self.scanner_status = save_scanner_status;
            }
            FONT_NAME_CODE => {
                self.scan_font_ident();
            }
            ETEX_REVISION_CODE => {}
            EXPANDED_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.scan_pdf_ext_toks();
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                self.begin_token_list(self.link(self.def_ref), INSERTED);
                self.set_link(self.def_ref, self.avail);
                self.avail = self.def_ref;
                self.dyn_used -= 1;
                self.def_ref = save_def_ref;
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDFTEX_REVISION_CODE => {}
            PDFTEX_BANNER_CODE => {}
            PDF_FONT_NAME_CODE | PDF_FONT_OBJNUM_CODE | PDF_FONT_SIZE_CODE => {
                self.scan_font_ident();
                if self.cur_val == FONT_BASE {
                    self.pdf_error(586, 862);
                }
                if c != PDF_FONT_SIZE_CODE {
                    self.pdf_check_vf_cur_val();
                    if !self.font_used[self.cur_val as usize] {
                        self.pdf_init_font_cur_val();
                    }
                }
            }
            PDF_PAGE_REF_CODE => {
                self.scan_int();
                if self.cur_val <= 0 {
                    self.pdf_error(863, 864);
                }
            }
            LEFT_MARGIN_KERN_CODE | RIGHT_MARGIN_KERN_CODE => {
                self.scan_register_num();
                if self.cur_val < 256 {
                    p = self.box_(self.cur_val);
                } else {
                    self.find_sa_element(4, self.cur_val, false);
                    if self.cur_ptr == 0 {
                        p = 0;
                    } else {
                        p = self.sa_ptr(self.cur_ptr);
                    };
                };
                if p == 0 || self.type_(p) != HLIST_NODE {
                    self.pdf_error(865, 866);
                }
            }
            PDF_XFORM_NAME_CODE => {
                self.scan_int();
                self.pdf_check_obj(8, self.cur_val);
            }
            PDF_ESCAPE_STRING_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.escapestring(self.str_start[s as usize]);
                let t0 = self.str_toks(b);
                self.set_link(4999987, t0);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_ESCAPE_NAME_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.escapename(self.str_start[s as usize]);
                let t1 = self.str_toks(b);
                self.set_link(4999987, t1);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_ESCAPE_HEX_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.escapehex(self.str_start[s as usize]);
                let t2 = self.str_toks(b);
                self.set_link(4999987, t2);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_UNESCAPE_HEX_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.unescapehex(self.str_start[s as usize]);
                let t3 = self.str_toks(b);
                self.set_link(4999987, t3);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_CREATION_DATE_CODE => {
                b = self.pool_ptr;
                self.getcreationdate();
                let t4 = self.str_toks(b);
                self.set_link(4999987, t4);
                self.begin_token_list(self.link(4999996), INSERTED);
                return;
            }
            PDF_FILE_MOD_DATE_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.getfilemoddate(s);
                let t5 = self.str_toks(b);
                self.set_link(4999987, t5);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_FILE_SIZE_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.getfilesize(s);
                let t6 = self.str_toks(b);
                self.set_link(4999987, t6);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_MDFIVE_SUM_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                booltemp = self.scan_keyword(867);
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.getmd5sum(s, booltemp);
                let t7 = self.str_toks(b);
                self.set_link(4999987, t7);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_FILE_DUMP_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.cur_val = 0;
                if self.scan_keyword(868) {
                    self.scan_int();
                    if self.cur_val < 0 {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(869);
                        self.help_ptr = 2;
                        self.help_line[1] = 870;
                        self.help_line[0] = 779;
                        self.int_error(self.cur_val);
                        self.cur_val = 0;
                    }
                }
                i = self.cur_val;
                self.cur_val = 0;
                if self.scan_keyword(871) {
                    self.scan_int();
                    if self.cur_val < 0 {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(872);
                        self.help_ptr = 2;
                        self.help_line[1] = 873;
                        self.help_line[0] = 779;
                        self.int_error(self.cur_val);
                        self.cur_val = 0;
                    }
                }
                j = self.cur_val;
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.getfiledump(s, i, j);
                let t8 = self.str_toks(b);
                self.set_link(4999987, t8);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_MATCH_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                booltemp = self.scan_keyword(874);
                i = -1;
                if self.scan_keyword(875) {
                    self.scan_int();
                    i = self.cur_val;
                }
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.scan_pdf_ext_toks();
                t = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                b = self.pool_ptr;
                self.matchstrings(s, t, i, booltemp);
                let t9 = self.str_toks(b);
                self.set_link(4999987, t9);
                self.flush_str(t);
                self.flush_str(s);
                self.begin_token_list(self.link(4999996), INSERTED);
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
                return;
            }
            PDF_LAST_MATCH_CODE => {
                self.scan_int();
                if self.cur_val < 0 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(876);
                    self.help_ptr = 2;
                    self.help_line[1] = 877;
                    self.help_line[0] = 779;
                    self.int_error(self.cur_val);
                    self.cur_val = 0;
                }
                b = self.pool_ptr;
                self.getmatch(self.cur_val);
                let t10 = self.str_toks(b);
                self.set_link(4999987, t10);
                self.begin_token_list(self.link(4999996), INSERTED);
                return;
            }
            PDF_STRCMP_CODE => {
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.compare_strings();
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                if u != 0 {
                    self.str_ptr -= 1;
                    u = 0;
                }
            }
            PDF_COLORSTACK_INIT_CODE => {
                booltemp = self.scan_keyword(878);
                if self.scan_keyword(879) {
                    self.cur_val = 2;
                } else if self.scan_keyword(878) {
                    self.cur_val = 1;
                } else {
                    self.cur_val = 0;
                };
                save_scanner_status = self.scanner_status;
                save_warning_index = self.warning_index;
                save_def_ref = self.def_ref;
                if self.str_start[self.str_ptr as usize] < self.pool_ptr {
                    u = self.make_string();
                }
                self.scan_pdf_ext_toks();
                s = self.tokens_to_string(self.def_ref);
                self.delete_token_ref(self.def_ref);
                self.def_ref = save_def_ref;
                self.warning_index = save_warning_index;
                self.scanner_status = save_scanner_status;
                self.cur_val = self.newcolorstack(s, self.cur_val, booltemp);
                self.flush_str(s);
                self.cur_val_level = INT_VAL;
                if self.cur_val < 0 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(880);
                    self.help_ptr = 2;
                    self.help_line[1] = 881;
                    self.help_line[0] = 882;
                    self.error();
                    self.cur_val = 0;
                    if u != 0 {
                        self.str_ptr -= 1;
                        u = 0;
                    }
                }
            }
            JOB_NAME_CODE => {
                if self.job_name == 0 {
                    self.open_log_file();
                }
            }
            UNIFORM_DEVIATE_CODE => {
                self.scan_int();
            }
            NORMAL_DEVIATE_CODE => {}
            PDF_INSERT_HT_CODE => {
                self.scan_register_num();
            }
            PDF_XIMAGE_BBOX_CODE => {
                self.scan_int();
                self.pdf_check_obj(9, self.cur_val);
                i = self.obj_ximage_data(self.cur_val);
                self.scan_int();
                j = self.cur_val;
                if j < 1 || j > 4 {
                    self.pdf_error(860, 883);
                }
            }
            _ => {}
        };
        old_setting = self.selector;
        self.selector = NEW_STRING;
        b = self.pool_ptr;
        match c {
            NUMBER_CODE => {
                self.print_int(self.cur_val);
            }
            ROMAN_NUMERAL_CODE => {
                self.print_roman_int(self.cur_val);
            }
            STRING_CODE => {
                if self.cur_cs != 0 {
                    self.sprint_cs(self.cur_cs);
                } else {
                    self.print_char(self.cur_chr);
                };
            }
            MEANING_CODE => {
                self.print_meaning();
            }
            FONT_NAME_CODE => {
                self.print(self.font_name[self.cur_val as usize]);
                if self.font_size[self.cur_val as usize]
                    != self.font_dsize[self.cur_val as usize]
                {
                    self.print(884);
                    self.print_scaled(self.font_size[self.cur_val as usize]);
                    self.print(314);
                }
            }
            ETEX_REVISION_CODE => {
                self.print(256);
            }
            PDFTEX_REVISION_CODE => {
                self.print(257);
            }
            PDFTEX_BANNER_CODE => {
                self.print(self.pdftex_banner);
            }
            PDF_FONT_NAME_CODE | PDF_FONT_OBJNUM_CODE => {
                if self.pdf_font_num[self.cur_val as usize] < 0 {
                    self.ff = -self.pdf_font_num[self.cur_val as usize];
                } else {
                    self.ff = self.cur_val;
                };
                if c == PDF_FONT_NAME_CODE {
                    self.print_int(
                        self.obj_info(self.pdf_font_num[self.ff as usize]),
                    );
                } else {
                    self.print_int(self.pdf_font_num[self.ff as usize]);
                };
            }
            PDF_FONT_SIZE_CODE => {
                self.print_scaled(self.font_size[self.cur_val as usize]);
                self.print(314);
            }
            PDF_PAGE_REF_CODE => {
                let t11 = self.get_obj(1, self.cur_val, false);
                self.print_int(t11);
            }
            LEFT_MARGIN_KERN_CODE => {
                p = self.list_ptr(p);
                while p != 0
                    && (self.cp_skipable(p)
                        || !self.is_char_node(p) && self.type_(p) == GLUE_NODE
                            && self.subtype(p) == 8)
                {
                    p = self.link(p);
                }
                if p != 0 && !self.is_char_node(p)
                    && self.type_(p) == MARGIN_KERN_NODE && self.subtype(p) == 0
                {
                    self.print_scaled(self.width(p));
                } else {
                    self.print(48);
                };
                self.print(314);
            }
            RIGHT_MARGIN_KERN_CODE => {
                q = self.list_ptr(p);
                p = self.prev_rightmost(q, 0);
                while p != 0
                    && (self.cp_skipable(p)
                        || !self.is_char_node(p) && self.type_(p) == GLUE_NODE
                            && self.subtype(p) == 9)
                {
                    p = self.prev_rightmost(q, p);
                }
                if p != 0 && !self.is_char_node(p)
                    && self.type_(p) == MARGIN_KERN_NODE && self.subtype(p) == 1
                {
                    self.print_scaled(self.width(p));
                } else {
                    self.print(48);
                };
                self.print(314);
            }
            PDF_XFORM_NAME_CODE => {
                self.print_int(self.obj_info(self.cur_val));
            }
            PDF_STRCMP_CODE => {
                self.print_int(self.cur_val);
            }
            PDF_COLORSTACK_INIT_CODE => {
                self.print_int(self.cur_val);
            }
            UNIFORM_DEVIATE_CODE => {
                let t12 = self.unif_rand(self.cur_val);
                self.print_int(t12);
            }
            NORMAL_DEVIATE_CODE => {
                let t13 = self.norm_rand();
                self.print_int(t13);
            }
            PDF_INSERT_HT_CODE => {
                i = self.cur_val;
                p = 4999999;
                while i >= self.subtype(self.link(p)) {
                    p = self.link(p);
                }
                if self.subtype(p) == i {
                    self.print_scaled(self.height(p));
                } else {
                    self.print(48);
                };
                self.print(314);
            }
            PDF_XIMAGE_BBOX_CODE => {
                if self.is_pdf_image(i) {
                    match j {
                        1 => {
                            let t14 = self.epdf_orig_x(i);
                            self.print_scaled(t14);
                        }
                        2 => {
                            let t15 = self.epdf_orig_y(i);
                            self.print_scaled(t15);
                        }
                        3 => {
                            let t16 = self.epdf_orig_x(i) + self.image_width(i);
                            self.print_scaled(t16);
                        }
                        4 => {
                            let t17 = self.epdf_orig_y(i) + self.image_height(i);
                            self.print_scaled(t17);
                        }
                        _ => {}
                    };
                } else {
                    self.print_scaled(0);
                };
                self.print(314);
            }
            JOB_NAME_CODE => {
                self.print(self.job_name);
            }
            _ => {}
        };
        self.selector = old_setting;
        let t18 = self.str_toks(b);
        self.set_link(4999987, t18);
        self.begin_token_list(self.link(4999996), INSERTED);
    }
    /// Now we can’t postpone the difficulties any longer; we must bravely tackle
    /// `scan_toks`. This function returns a pointer to the tail of a new token
    /// list, and it also makes `def_ref` point to the reference count at the
    /// head of that list.
    ///
    /// There are two boolean parameters, `macro_def` and `xpand`. If `macro_def`
    /// is true, the goal is to create the token list for a macro definition;
    /// otherwise the goal is to create the token list for some other TeX primitive: `\mark`, `\output`, `\everypar`, `\lowercase`,
    /// `\uppercase`, `\message`, `\errmessage`, `\write`, or
    /// `\special`. In the latter cases a left brace must be scanned next; this
    /// left brace will not be part of the token list, nor will the matching right
    /// brace that comes at the end. If `xpand` is false, the token list will
    /// simply be copied from the input using `get_token`. Otherwise all expandable
    /// tokens will be expanded until unexpandable tokens are left, except that
    /// the results of expanding ‘`\the`’ are not expanded further.
    /// If both `macro_def` and `xpand` are true, the expansion applies
    /// only to the macro body (i.e., to the material following the first
    /// `left_brace` character).
    ///
    /// The value of `cur_cs` when `scan_toks` begins should be the `eqtb`
    /// address of the control sequence to display in “runaway” error
    /// messages.
    ///
    /// §505
    pub fn scan_toks(&mut self, mut macro_def: bool, mut xpand: bool) -> i32 {
        let mut ret: i32 = 0;
        let mut t: i32 = 0;
        let mut s: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut unbalance: i32 = 0;
        let mut hash_brace: i32 = 0;
        'l40: {
            if macro_def {
                self.scanner_status = DEFINING;
            } else {
                self.scanner_status = ABSORBING;
            };
            self.warning_index = self.cur_cs;
            self.def_ref = self.get_avail();
            self.set_token_ref_count(self.def_ref, 0);
            p = self.def_ref;
            hash_brace = 0;
            t = ZERO_TOKEN;
            if macro_def {
                'l30: {
                    'l31: loop {
                        'l22_loop: loop {
                            self.get_token();
                            if self.cur_tok < RIGHT_BRACE_LIMIT {
                                break 'l31;
                            }
                            if self.cur_cmd == MAC_PARAM {
                                s = MATCH_TOKEN + self.cur_chr;
                                self.get_token();
                                if self.cur_tok < LEFT_BRACE_LIMIT {
                                    hash_brace = self.cur_tok;
                                    q = self.get_avail();
                                    self.set_link(p, q);
                                    self.set_info(q, self.cur_tok);
                                    p = q;
                                    q = self.get_avail();
                                    self.set_link(p, q);
                                    self.set_info(q, END_MATCH_TOKEN);
                                    p = q;
                                    break 'l30;
                                }
                                if t == 3129 {
                                    if self.interaction == ERROR_STOP_MODE {}
                                    self.print_nl(264);
                                    self.print(887);
                                    self.help_ptr = 2;
                                    self.help_line[1] = 888;
                                    self.help_line[0] = 889;
                                    self.error();
                                    continue 'l22_loop;
                                } else {
                                    t += 1;
                                    if self.cur_tok != t {
                                        if self.interaction == ERROR_STOP_MODE {}
                                        self.print_nl(264);
                                        self.print(890);
                                        self.help_ptr = 2;
                                        self.help_line[1] = 891;
                                        self.help_line[0] = 892;
                                        self.back_error();
                                    }
                                    self.cur_tok = s;
                                };
                            }
                            q = self.get_avail();
                            self.set_link(p, q);
                            self.set_info(q, self.cur_tok);
                            p = q;
                            break 'l22_loop;
                        };
                    };
                    q = self.get_avail();
                    self.set_link(p, q);
                    self.set_info(q, END_MATCH_TOKEN);
                    p = q;
                    if self.cur_cmd == RIGHT_BRACE {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(733);
                        self.align_state += 1;
                        self.help_ptr = 2;
                        self.help_line[1] = 885;
                        self.help_line[0] = 886;
                        self.error();
                        break 'l40;
                    }
                };
            } else {
                self.scan_left_brace();
            };
            unbalance = 1;
            loop {
                if xpand {
                    'l32: loop {
                        self.get_next();
                        if self.cur_cmd >= CALL {
                            if self.info(self.link(self.cur_chr)) == PROTECTED_TOKEN {
                                self.cur_cmd = RELAX;
                                self.cur_chr = NO_EXPAND_FLAG;
                            }
                        }
                        if self.cur_cmd <= MAX_COMMAND {
                            break 'l32;
                        }
                        if self.cur_cmd != THE {
                            self.expand();
                        } else {
                            q = self.the_toks();
                            if self.link(4999996) != 0 {
                                self.set_link(p, self.link(4999996));
                                p = q;
                            }
                        };
                    };
                    self.x_token();
                } else {
                    self.get_token();
                };
                if self.cur_tok < RIGHT_BRACE_LIMIT {
                    if self.cur_cmd < RIGHT_BRACE {
                        unbalance += 1;
                    } else {
                        unbalance -= 1;
                        if unbalance == 0 {
                            break 'l40;
                        }
                    };
                } else if self.cur_cmd == MAC_PARAM {
                    if macro_def {
                        s = self.cur_tok;
                        if xpand {
                            self.get_x_token();
                        } else {
                            self.get_token();
                        };
                        if self.cur_cmd != MAC_PARAM {
                            if self.cur_tok <= ZERO_TOKEN || self.cur_tok > t {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(264);
                                self.print(893);
                                self.sprint_cs(self.warning_index);
                                self.help_ptr = 3;
                                self.help_line[2] = 894;
                                self.help_line[1] = 895;
                                self.help_line[0] = 896;
                                self.back_error();
                                self.cur_tok = s;
                            } else {
                                self.cur_tok = 1232 + self.cur_chr;
                            };
                        }
                    }
                }
                q = self.get_avail();
                self.set_link(p, q);
                self.set_info(q, self.cur_tok);
                p = q;
            };
        };
        self.scanner_status = NORMAL;
        if hash_brace != 0 {
            q = self.get_avail();
            self.set_link(p, q);
            self.set_info(q, hash_brace);
            p = q;
        }
        ret = p;
        ret
    }
    /// The `read_toks` procedure constructs a token list like that for any
    /// macro definition, and makes `cur_val` point to it. Parameter `r` points
    /// to the control sequence that will receive this token list.
    ///
    /// §514
    pub fn read_toks(&mut self, mut n: i32, mut r: i32, mut j: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut s: i32 = 0;
        let mut m: i32 = 0;
        self.scanner_status = DEFINING;
        self.warning_index = r;
        self.def_ref = self.get_avail();
        self.set_token_ref_count(self.def_ref, 0);
        p = self.def_ref;
        q = self.get_avail();
        self.set_link(p, q);
        self.set_info(q, END_MATCH_TOKEN);
        p = q;
        if n < 0 || n > 15 {
            m = 16;
        } else {
            m = n;
        };
        s = self.align_state;
        self.align_state = 1000000;
        loop {
            'l30: {
                self.begin_file_reading();
                self.set_name(m + 1);
                if self.read_open[m as usize] as i32 == CLOSED {
                    if self.interaction > NONSTOP_MODE {
                        if n < 0 {
                            self.print(347);
                            self.term_input();
                        } else {
                            self.print_ln();
                            self.sprint_cs(r);
                            self.print(61);
                            self.term_input();
                            n = -1;
                        };
                    } else {
                        self.fatal_error(897);
                    };
                } else if self.read_open[m as usize] as i32 == JUST_OPEN {
                    if {
                        let mut t0 = take(&mut self.read_file[m as usize]);
                        let r1 = self.input_ln(&mut t0, false);
                        self.read_file[m as usize] = t0;
                        r1
                    } {
                        self.read_open[m as usize] = NORMAL as u8;
                    } else {
                        let mut t2 = take(&mut self.read_file[m as usize]);
                        let r3 = self.a_close(&mut t2);
                        self.read_file[m as usize] = t2;
                        r3;
                        self.read_open[m as usize] = CLOSED as u8;
                    };
                } else if !{
                    let mut t4 = take(&mut self.read_file[m as usize]);
                    let r5 = self.input_ln(&mut t4, true);
                    self.read_file[m as usize] = t4;
                    r5
                } {
                    let mut t6 = take(&mut self.read_file[m as usize]);
                    let r7 = self.a_close(&mut t6);
                    self.read_file[m as usize] = t6;
                    r7;
                    self.read_open[m as usize] = CLOSED as u8;
                    if self.align_state != 1000000 {
                        self.runaway();
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(898);
                        self.print_esc(605);
                        self.help_ptr = 1;
                        self.help_line[0] = 899;
                        self.align_state = 1000000;
                        self.set_limit(0);
                        self.error();
                    }
                }
                self.set_limit(self.last);
                if self.end_line_char() < 0 || self.end_line_char() > 255 {
                    self.set_limit(self.limit() - 1);
                } else {
                    self.buffer[self.limit() as usize] = self.end_line_char() as u8;
                };
                self.first = self.limit() + 1;
                self.set_loc(self.start());
                self.set_state(NEW_LINE);
                if j == 1 {
                    while self.loc() <= self.limit() {
                        self.cur_chr = self.buffer[self.loc() as usize] as i32;
                        self.set_loc(self.loc() + 1);
                        if self.cur_chr == 32 {
                            self.cur_tok = SPACE_TOKEN;
                        } else {
                            self.cur_tok = self.cur_chr + OTHER_TOKEN;
                        };
                        q = self.get_avail();
                        self.set_link(p, q);
                        self.set_info(q, self.cur_tok);
                        p = q;
                    }
                    break 'l30;
                }
                loop {
                    self.get_token();
                    if self.cur_tok == 0 {
                        break 'l30;
                    }
                    if self.align_state < 1000000 {
                        loop {
                            self.get_token();
                            if self.cur_tok == 0 {
                                break;
                            }
                        };
                        self.align_state = 1000000;
                        break 'l30;
                    }
                    q = self.get_avail();
                    self.set_link(p, q);
                    self.set_info(q, self.cur_tok);
                    p = q;
                };
            };
            self.end_file_reading();
            if self.align_state == 1000000 {
                break;
            }
        };
        self.cur_val = self.def_ref;
        self.scanner_status = NORMAL;
        self.align_state = s;
    }
}
