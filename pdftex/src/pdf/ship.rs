//! Shipping pages and forms out as PDF.
//!
//! Methods of [`Tex`]:
//!
//! - [`pdf_out_literal`](crate::Tex::pdf_out_literal): To ship out a TeX box to PDF page description we need to implement `pdf_hlist_out`, `pdf_vlist_out` and `pdf_ship_out`, which are equivalent to the TeX’ original `hlist_out`, `vlist_out` and `ship_out` resp.
//! - [`pdf_out_colorstack`](crate::Tex::pdf_out_colorstack)
//! - [`pdf_out_colorstack_startpage`](crate::Tex::pdf_out_colorstack_startpage)
//! - [`pdf_out_setmatrix`](crate::Tex::pdf_out_setmatrix)
//! - [`pdf_out_save`](crate::Tex::pdf_out_save)
//! - [`pdf_out_restore`](crate::Tex::pdf_out_restore)
//! - [`pdf_special`](crate::Tex::pdf_special)
//! - [`pdf_print_toks`](crate::Tex::pdf_print_toks): Print tokens list `p`.
//! - [`pdf_print_toks_ln`](crate::Tex::pdf_print_toks_ln): Print tokens list `p`.
//! - [`pdf_write_obj`](crate::Tex::pdf_write_obj): Write a raw PDF object.
//! - [`pdf_write_image`](crate::Tex::pdf_write_image): Write an image.
//! - [`pdf_print_rect_spec`](crate::Tex::pdf_print_rect_spec): Prints a rect spec.
//! - [`pdf_hlist_out`](crate::Tex::pdf_hlist_out): Output an `hlist_node` box.
//! - [`pdf_vlist_out`](crate::Tex::pdf_vlist_out): Output a `pdf_vlist_node` box.
//! - [`fix_pdfoutput`](crate::Tex::fix_pdfoutput): `fix_pdfoutput` freezes `pdfoutput` when something has been written to the output.
//! - [`pdf_ship_out`](crate::Tex::pdf_ship_out): Output the box `p`.
//! - [`ship_out`](crate::Tex::ship_out): Output the box `p`.
//! - [`pdf_fix_dest`](crate::Tex::pdf_fix_dest): Destinations that have been referenced but don’t exists have `obj_dest_ptr=null`.
//! - [`pdf_fix_struct_dest`](crate::Tex::pdf_fix_struct_dest): The same for structure destinations, except that there is no sensible default object to point to.
//! - [`pdf_print_info`](crate::Tex::pdf_print_info): Print info object.
//!
//! # PDF shipping out
//!
//! Part 32f of the book, §734 to §822.
//!
//! ## §735
//!
//! Similar to [`vlist_out`], [`pdf_vlist_out`] needs to be declared forward.
//!
//! ## §763
//!
//! Here we write out the header for Form.
//!
//! ## §768
//!
//! We need to write forms last, since the recursive call to [`ship_out`]
//! would reset global state such as `pdfpagegroupval`, which is needed
//! while writing images.
//!
//! ## §771
//!
//! In the end of shipping out a page we reset all the lists holding objects
//! have been created during the page shipping.
//!
//! ## §782
//!
//! When flushing pending forms we need to save and restore resource lists
//! ([`pdf_font_list`], [`pdf_obj_list`], [`pdf_xform_list`] and [`pdf_ximage_list`]),
//! which are also used by page shipping.
//!
//! ## §794
//!
//! In the end we must flush PDF objects that cannot be written out
//! immediately after shipping out pages.
//!
//! ## §801
//!
//! Now the finish of PDF output file. At this moment all Page objects
//! are already written completely to PDF output file.
//!
//! ## §809
//!
//! We will generate in each single step the parents of all Pages/Page objects in
//! the previous level. These new generated Pages object will create a new level of
//! the Pages tree. We will repeat this until we have only one Pages object. This
//! one will be the Root object.
//!
//! ## §811
//!
//! The name tree is very similar to Pages tree so its construction should be
//! certain from Pages tree construction. For intermediate node [`obj_info`] will be
//! the first name and [`obj_link`] will be the last name in `\Limits` array.
//! Note that [`pdf_dest_names_ptr`] will be less than [`obj_ptr`], so we test if
//! `k < pdf_dest_names_ptr` then `k` is index of leaf in [`dest_names`]; else
//! `k` will be index in [`obj_tab`] of some intermediate node.
//!
//! [`dest_names`]: field@crate::extensions::Extensions::dest_names
//! [`obj_info`]: crate::pdf::objects::PdfObjects::obj_info
//! [`obj_link`]: crate::pdf::objects::PdfObjects::obj_link
//! [`obj_ptr`]: field@crate::pdf::objects::PdfObjects::obj_ptr
//! [`obj_tab`]: field@crate::pdf::objects::PdfObjects::obj_tab
//! [`pdf_dest_names_ptr`]: field@crate::extensions::Extensions::pdf_dest_names_ptr
//! [`pdf_font_list`]: field@crate::pdf::fonts::PdfFonts::pdf_font_list
//! [`pdf_obj_list`]: field@crate::extensions::Extensions::pdf_obj_list
//! [`pdf_vlist_out`]: crate::Tex::pdf_vlist_out
//! [`pdf_xform_list`]: field@crate::extensions::Extensions::pdf_xform_list
//! [`pdf_ximage_list`]: field@crate::extensions::Extensions::pdf_ximage_list
//! [`ship_out`]: crate::Tex::ship_out
//! [`vlist_out`]: crate::Tex::vlist_out

use crate::Tex;
use crate::config::{MAX_PRINT_LINE, POOL_SIZE};
use crate::system::External;
use crate::strings::{PoolPointer, StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::{NEW_STRING, Selector};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::*;
use crate::equivalents::Equivalents;
use crate::input::{INSERTED, WRITE_TEXT};
use crate::input::files::b_close;
use crate::fonts::InternalFontNumber;
use crate::dvi::ship::{DLIST, LEFT_TO_RIGHT, REVERSED, RIGHT_TO_LEFT};
use crate::pdf::output::{PDF_OP_BUF_SIZE, PdfOutput, fix_int};
use crate::pdf::fonts::{NEW_FONT_TYPE, VIRTUAL_FONT_TYPE};
use crate::extensions::{DestNameEntry, Extensions, SPECIAL_NODE};
use crate::etex::EDGE_NODE;
use pascal_rt::{PascalFile, odd, round, zero};

/// Shipping pages and forms out as PDF.
pub struct PdfShip {
    /// §781
    pub saved_pdf_cur_form: i32,
    /// The complete banner.
    ///
    /// §818
    pub pdftex_banner: StrNumber,
}

impl Default for PdfShip {
    fn default() -> Self {
        PdfShip {
            saved_pdf_cur_form: 0,
            pdftex_banner: StrNumber(0),
        }
    }
}

impl Extensions {
    /// Sorts [`dest_names`] by names.
    ///
    /// §800
    ///
    /// [`dest_names`]: field@crate::extensions::Extensions::dest_names
    pub fn sort_dest_names(&mut self, mut l: i32, mut r: i32, strings: &mut StringPool) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut s: StrNumber = StrNumber(0);
        let mut e: DestNameEntry = zero();
        i = l;
        j = r;
        s = self.dest_names[((l + r) / 2) as usize].objname;
        loop {
            while strings.str_less_str(self.dest_names[i as usize].objname, s) {
                i += 1;
            }
            while strings.str_less_str(s, self.dest_names[j as usize].objname) {
                j -= 1;
            }
            if i <= j {
                e = self.dest_names[i as usize];
                self.dest_names[i as usize] = self.dest_names[j as usize];
                self.dest_names[j as usize] = e;
                i += 1;
                j -= 1;
            }
            if i > j {
                break;
            }
        };
        if l < j {
            self.sort_dest_names(l, j, strings);
        }
        if i < r {
            self.sort_dest_names(i, r, strings);
        }
    }
}

impl Memory {
    /// §779
    pub fn flush_whatsit_node(
        &mut self,
        mut p: Pointer,
        mut s: i32,
    ) -> Result<(), Exit> {
        self.set_type(p, WHATSIT_NODE);
        self.set_subtype(p, s);
        if self.link(p) != 0 {
            return Err(Exit::PdfError(StrNumber(1157), StrNumber(1158)));
        }
        self.flush_node_list(p)?;
        Ok(())
    }
}

impl PdfOutput {
    /// `fix_pdf_draftmode` freezes `pdfdraftmode` when something has been written to
    /// the output and also switches some things off when draftmode is on.
    ///
    /// §755
    pub fn fix_pdf_draftmode(
        &mut self,
        equivalents: &mut Equivalents,
    ) -> Result<(), Exit> {
        if !self.fixed_pdf_draftmode_set {
            self.fixed_pdf_draftmode = equivalents.pdf_draftmode();
            self.fixed_pdf_draftmode_set = true;
        } else if self.fixed_pdf_draftmode != equivalents.pdf_draftmode() {
            return Err(Exit::PdfError(StrNumber(1004), StrNumber(1126)));
        }
        if self.fixed_pdf_draftmode_set && self.fixed_pdf_draftmode > 0 {
            self.fixed_pdf_draftmode_set = true;
            equivalents.set_pdf_compress_level(0);
            self.fixed_pdf_objcompresslevel = 0;
        }
        Ok(())
    }
}

impl StringPool {
    /// `substr_of_str` is used in [`pdf_ship_out`] and [`pdf_print_info`].
    ///
    /// §756
    ///
    /// [`pdf_print_info`]: crate::Tex::pdf_print_info
    /// [`pdf_ship_out`]: crate::Tex::pdf_ship_out
    pub fn substr_of_str(&mut self, mut s: StrNumber, mut t: StrNumber) -> bool {
        let mut ret: bool = false;
        let mut j: PoolPointer = PoolPointer(0);
        let mut k: PoolPointer = PoolPointer(0);
        let mut kk: PoolPointer = PoolPointer(0);
        k = self.str_start[t.index()];
        while k < self.str_start[(t + 1).index()] - self.length(s) {
            'l22: {
                j = self.str_start[s.index()];
                kk = k;
                while j < self.str_start[(s + 1).index()] {
                    if self.str_pool[j.index()] as i32
                        != self.str_pool[kk.index()] as i32
                    {
                        break 'l22;
                    }
                    j += 1;
                    kk += 1;
                }
                ret = true;
                return ret;
            };
            k += 1;
        }
        ret = false;
        ret
    }

    /// Compare two pdf strings.
    ///
    /// Finishing the PDF output file.
    ///
    /// The following procedures sort the table of destination names.
    ///
    /// §800
    pub fn str_less_str(&mut self, mut s1: StrNumber, mut s2: StrNumber) -> bool {
        let mut ret: bool = false;
        let mut j1: PoolPointer = PoolPointer(0);
        let mut j2: PoolPointer = PoolPointer(0);
        let mut e1: PoolPointer = PoolPointer(0);
        let mut e2: PoolPointer = PoolPointer(0);
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        j1 = self.str_start[s1.index()];
        j2 = self.str_start[s2.index()];
        e1 = j1 + self.length(s1);
        e2 = j2 + self.length(s2);
        while j1 < e1 && j2 < e2 {
            c1 = self.str_pool[j1.index()] as i32;
            j1 += 1;
            if c1 == 92 && j1 < e1 {
                c1 = self.str_pool[j1.index()] as i32;
                j1 += 1;
                if c1 >= 48 && c1 <= 55 {
                    c1 -= 48;
                    if j1 < e1 && self.str_pool[j1.index()] as i32 >= 48
                        && self.str_pool[j1.index()] as i32 <= 55
                    {
                        c1 = 8 * c1 + self.str_pool[j1.index()] as i32 - 48;
                        j1 += 1;
                        if j1 < e1 && self.str_pool[j1.index()] as i32 >= 48
                            && self.str_pool[j1.index()] as i32 <= 55 && c1 < 32
                        {
                            c1 = 8 * c1 + self.str_pool[j1.index()] as i32 - 48;
                            j1 += 1;
                        }
                    }
                } else {
                    match c1 {
                        98 => {
                            c1 = 8;
                        }
                        102 => {
                            c1 = 12;
                        }
                        110 => {
                            c1 = 10;
                        }
                        114 => {
                            c1 = 13;
                        }
                        116 => {
                            c1 = 9;
                        }
                        _ => {}
                    };
                };
            }
            c2 = self.str_pool[j2.index()] as i32;
            j2 += 1;
            if c2 == 92 && j2 < e2 {
                c2 = self.str_pool[j2.index()] as i32;
                j2 += 1;
                if c2 >= 48 && c2 <= 55 {
                    c2 -= 48;
                    if j2 < e2 && self.str_pool[j2.index()] as i32 >= 48
                        && self.str_pool[j2.index()] as i32 <= 55
                    {
                        c2 = 8 * c2 + self.str_pool[j2.index()] as i32 - 48;
                        j2 += 1;
                        if j2 < e2 && self.str_pool[j2.index()] as i32 >= 48
                            && self.str_pool[j2.index()] as i32 <= 55 && c2 < 32
                        {
                            c2 = 8 * c2 + self.str_pool[j2.index()] as i32 - 48;
                            j2 += 1;
                        }
                    }
                } else {
                    match c2 {
                        98 => {
                            c2 = 8;
                        }
                        102 => {
                            c2 = 12;
                        }
                        110 => {
                            c2 = 10;
                        }
                        114 => {
                            c2 = 13;
                        }
                        116 => {
                            c2 = 9;
                        }
                        _ => {}
                    };
                };
            }
            if c1 < c2 {
                ret = true;
                return ret;
            } else if c1 > c2 {
                ret = false;
                return ret;
            }
        }
        if j1 >= e1 && j2 < e2 {
            ret = true;
        } else {
            ret = false;
        };
        ret
    }
}

/// # Shipping pages and forms out as PDF
///
/// See [`pdf::ship`](crate::pdf::ship).
impl Tex {
    /// To ship out a TeX box to PDF page description we need to implement
    /// [`pdf_hlist_out`], [`pdf_vlist_out`] and [`pdf_ship_out`], which are equivalent to
    /// the TeX’ original [`hlist_out`], [`vlist_out`] and [`ship_out`] resp. But first we
    /// need to declare some procedures needed in [`pdf_hlist_out`] and [`pdf_vlist_out`].
    ///
    /// §734
    ///
    /// [`hlist_out`]: crate::Tex::hlist_out
    /// [`pdf_hlist_out`]: crate::Tex::pdf_hlist_out
    /// [`pdf_ship_out`]: crate::Tex::pdf_ship_out
    /// [`pdf_vlist_out`]: crate::Tex::pdf_vlist_out
    /// [`ship_out`]: crate::Tex::ship_out
    /// [`vlist_out`]: crate::Tex::vlist_out
    pub fn pdf_out_literal(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut s: StrNumber = StrNumber(0);
        let mut h: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut old_mode: i32 = 0;
        old_setting = self.printer.selector;
        if self.memory.subtype(p) == 8 {
            q = self.get_avail()?;
            self.memory.set_info(q, 637);
            r = self.get_avail()?;
            self.memory.set_link(q, r);
            self.memory.set_info(r, 619617);
            self.begin_token_list(q, INSERTED)?;
            self.begin_token_list(self.memory.write_tokens(p), WRITE_TEXT)?;
            q = self.get_avail()?;
            self.memory.set_info(q, 379);
            self.begin_token_list(q, INSERTED)?;
            old_mode = self.modes.mode();
            self.modes.set_mode(0);
            self.input.cur_cs = self.printer.write_loc;
            q = self.scan_toks(false, true)?;
            self.get_token()?;
            if self.input.cur_tok != 619617 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1895, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1896);
                self.errors.help_line[0] = StrNumber(1416);
                self.error()?;
                loop {
                    self.get_token()?;
                    if self.input.cur_tok == 619617 {
                        break;
                    }
                };
            }
            self.modes.set_mode(old_mode);
            self.end_token_list()?;
            h = self.input.def_ref;
        } else {
            h = Pointer(self.memory.pdf_literal_data(p));
        };
        self.printer.selector = NEW_STRING;
        self.show_token_list(
            self.memory.link(h).0,
            0,
            POOL_SIZE - self.strings.pool_ptr.0,
        );
        self.printer.selector = old_setting;
        s = self.strings.make_string()?;
        self.literal(s, self.memory.pdf_literal_mode(p), false)?;
        self.strings.flush_str(s);
        if self.memory.subtype(p) == 8 {
            self.memory.flush_list(self.input.def_ref);
        }
        Ok(())
    }

    /// §734
    pub fn pdf_out_colorstack(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut s: StrNumber = StrNumber(0);
        let mut cmd: i32 = 0;
        let mut stack_no: i32 = 0;
        let mut literal_mode: i32 = 0;
        cmd = self.memory.pdf_colorstack_cmd(p);
        stack_no = self.memory.pdf_colorstack_stack(p);
        if stack_no >= self.colorstackused() {
            self.printer
                .print_nl(StrNumber(347), &mut self.equivalents, &mut self.strings);
            self.printer.print(1119, &mut self.equivalents, &mut self.strings);
            self.printer.print_int(stack_no, &mut self.equivalents, &mut self.strings);
            self.printer.print(1120, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_nl(StrNumber(347), &mut self.equivalents, &mut self.strings);
            return Ok(());
        }
        match cmd {
            0 | 1 => {
                old_setting = self.printer.selector;
                self.printer.selector = NEW_STRING;
                self.show_token_list(
                    self.memory.link(Pointer(self.memory.pdf_colorstack_data(p))).0,
                    0,
                    POOL_SIZE - self.strings.pool_ptr.0,
                );
                self.printer.selector = old_setting;
                s = self.strings.make_string()?;
                if cmd == 0 {
                    literal_mode = self.colorstackset(stack_no, s.0);
                } else {
                    literal_mode = self.colorstackpush(stack_no, s.0);
                };
                if self.strings.length(s) > 0 {
                    self.literal(s, literal_mode, false)?;
                }
                self.strings.flush_str(s);
                return Ok(());
            }
            2 => {
                literal_mode = self.colorstackpop(stack_no);
            }
            3 => {
                literal_mode = self.colorstackcurrent(stack_no);
            }
            _ => {
                return Err(Exit::Confusion(StrNumber(1121)));
            }
        };
        if self.strings.cur_length() > 0 {
            s = self.strings.make_string()?;
            self.literal(s, literal_mode, false)?;
            self.strings.flush_str(s);
        }
        Ok(())
    }

    /// §734
    pub fn pdf_out_colorstack_startpage(&mut self) -> Result<(), Exit> {
        let mut i: i32 = 0;
        let mut max: i32 = 0;
        let mut start_status: i32 = 0;
        let mut literal_mode: i32 = 0;
        let mut s: StrNumber = StrNumber(0);
        i = 0;
        max = self.colorstackused();
        while i < max {
            start_status = self.colorstackskippagestart(i);
            if start_status == 0 {
                literal_mode = self.colorstackcurrent(i);
                if self.strings.cur_length() > 0 {
                    s = self.strings.make_string()?;
                    self.literal(s, literal_mode, false)?;
                    self.strings.flush_str(s);
                }
            }
            i += 1;
        }
        Ok(())
    }

    /// §734
    pub fn pdf_out_setmatrix(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut s: StrNumber = StrNumber(0);
        old_setting = self.printer.selector;
        self.printer.selector = NEW_STRING;
        self.show_token_list(
            self.memory.link(Pointer(self.memory.pdf_setmatrix_data(p))).0,
            0,
            POOL_SIZE - self.strings.pool_ptr.0,
        );
        self.printer.selector = old_setting;
        if self.strings.pool_ptr + 7 > POOL_SIZE {
            return Err(
                Exit::Overflow(StrNumber(259), POOL_SIZE - self.strings.init_pool_ptr.0),
            );
        }
        self.strings.str_pool[self.strings.pool_ptr.index()] = 0;
        if self
            .pdfsetmatrix(
                self.strings.str_start[self.strings.str_ptr.index()].0,
                self.dvi.cur_h.0,
                (self.extensions.cur_page_height - self.dvi.cur_v).0,
            ) == 1
        {
            if self.strings.pool_ptr + 7 > POOL_SIZE {
                return Err(
                    Exit::Overflow(
                        StrNumber(259),
                        POOL_SIZE - self.strings.init_pool_ptr.0,
                    ),
                );
            }
            self.strings.str_pool[self.strings.pool_ptr.index()] = 32;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = 48;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = 32;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = 48;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = 32;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = 99;
            self.strings.pool_ptr += 1;
            self.strings.str_pool[self.strings.pool_ptr.index()] = 109;
            self.strings.pool_ptr += 1;
            s = self.strings.make_string()?;
            self.literal(s, 0, false)?;
        } else {
            return Err(Exit::PdfError(StrNumber(1122), StrNumber(1123)));
        };
        self.strings.flush_str(s);
        Ok(())
    }

    /// §734
    pub fn pdf_out_save(&mut self, mut p: Pointer) -> Result<(), Exit> {
        self.checkpdfsave(self.dvi.cur_h.0, self.dvi.cur_v.0);
        self.literal(StrNumber(113), 0, false)?;
        Ok(())
    }

    /// §734
    pub fn pdf_out_restore(&mut self, mut p: Pointer) -> Result<(), Exit> {
        self.checkpdfrestore(self.dvi.cur_h.0, self.dvi.cur_v.0);
        self.literal(StrNumber(81), 0, false)?;
        Ok(())
    }

    /// §734
    pub fn pdf_special(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut old_setting: Selector = Selector(0);
        let mut s: StrNumber = StrNumber(0);
        let mut h: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut old_mode: i32 = 0;
        old_setting = self.printer.selector;
        self.printer.selector = self.printer.selector;
        if self.memory.subtype(p) == 4 {
            q = self.get_avail()?;
            self.memory.set_info(q, 637);
            r = self.get_avail()?;
            self.memory.set_link(q, r);
            self.memory.set_info(r, 619617);
            self.begin_token_list(q, INSERTED)?;
            self.begin_token_list(self.memory.write_tokens(p), WRITE_TEXT)?;
            q = self.get_avail()?;
            self.memory.set_info(q, 379);
            self.begin_token_list(q, INSERTED)?;
            old_mode = self.modes.mode();
            self.modes.set_mode(0);
            self.input.cur_cs = self.printer.write_loc;
            q = self.scan_toks(false, true)?;
            self.get_token()?;
            if self.input.cur_tok != 619617 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1895, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1896);
                self.errors.help_line[0] = StrNumber(1416);
                self.error()?;
                loop {
                    self.get_token()?;
                    if self.input.cur_tok == 619617 {
                        break;
                    }
                };
            }
            self.modes.set_mode(old_mode);
            self.end_token_list()?;
            h = self.input.def_ref;
        } else {
            h = self.memory.write_tokens(p);
        };
        self.printer.selector = NEW_STRING;
        self.show_token_list(
            self.memory.link(h).0,
            0,
            POOL_SIZE - self.strings.pool_ptr.0,
        );
        self.printer.selector = old_setting;
        s = self.strings.make_string()?;
        self.literal(s, 3, true)?;
        self.strings.flush_str(s);
        if self.memory.subtype(p) == 4 {
            self.memory.flush_list(self.input.def_ref);
        }
        Ok(())
    }

    /// Print tokens list `p`.
    ///
    /// §734
    pub fn pdf_print_toks(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut s: StrNumber = StrNumber(0);
        s = self.tokens_to_string(p)?;
        if self.strings.length(s) > 0 {
            self.pdf_print(s)?;
        }
        self.strings.flush_str(s);
        Ok(())
    }

    /// Print tokens list `p`.
    ///
    /// §734
    pub fn pdf_print_toks_ln(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut s: StrNumber = StrNumber(0);
        s = self.tokens_to_string(p)?;
        if self.strings.length(s) > 0 {
            self.pdf_print(s)?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        }
        self.strings.flush_str(s);
        Ok(())
    }

    /// Write a raw PDF object.
    ///
    /// §779
    pub fn pdf_write_obj(&mut self, mut n: i32) -> Result<(), Exit> {
        let mut s: StrNumber = StrNumber(0);
        let mut f: PascalFile<u8> = zero();
        s = self.tokens_to_string(self.pdf_objects.obj_obj_data(n, &self.pdf_memory))?;
        self.memory.delete_token_ref(self.pdf_objects.obj_obj_data(n, &self.pdf_memory));
        self.pdf_objects.set_obj_obj_data(n, Pointer(0), &mut self.pdf_memory);
        if self.pdf_objects.obj_obj_is_stream(n, &self.pdf_memory) > 0 {
            self.pdf_begin_dict(n, 0)?;
            if self.pdf_objects.obj_obj_stream_attr(n, &self.pdf_memory) != 0 {
                self.pdf_print_toks_ln(
                    self.pdf_objects.obj_obj_stream_attr(n, &self.pdf_memory),
                )?;
                self.memory
                    .delete_token_ref(
                        self.pdf_objects.obj_obj_stream_attr(n, &self.pdf_memory),
                    );
                self.pdf_objects
                    .set_obj_obj_stream_attr(n, Pointer(0), &mut self.pdf_memory);
            }
            self.pdf_begin_stream()?;
        } else {
            self.pdf_begin_obj(n, 1)?;
        };
        if self.pdf_objects.obj_obj_is_file(n, &self.pdf_memory) > 0 {
            self.files.cur_name = s;
            self.files.cur_area = StrNumber(347);
            self.files.cur_ext = StrNumber(347);
            self.files
                .pack_file_name(
                    self.files.cur_name,
                    self.files.cur_area,
                    self.files.cur_ext,
                    &mut self.strings,
                );
            if !(self.find_input() && self.files.b_open_in(&mut f)) {
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(s.0, &mut self.equivalents, &mut self.strings);
                self.printer.print(1154, &mut self.equivalents, &mut self.strings);
                return Err(Exit::PdfError(StrNumber(1155), StrNumber(1156)));
            }
            self.printer.print(1059, &mut self.equivalents, &mut self.strings);
            self.printer.print(s.0, &mut self.equivalents, &mut self.strings);
            if !f.eof() {
                while !f.eof() {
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
                    })[self.pdf_output.pdf_ptr as usize] = f.cur as i32 as u8;
                    self.pdf_output.pdf_ptr += 1;
                    f.get();
                }
                if !(self.pdf_objects.obj_obj_is_stream(n, &self.pdf_memory) != 0)
                    && self.pdf_output.pdf_ptr > 0
                    && ({
                        if self.pdf_output.pdf_buf == 0 {
                            &mut self.pdf_output.pdf_op_buf
                        } else {
                            &mut self.pdf_output.pdf_os_buf
                        }
                    })[(self.pdf_output.pdf_ptr - 1) as usize] as i32 != 10
                {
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
                }
            }
            self.printer.print(1011, &mut self.equivalents, &mut self.strings);
            b_close(&mut f);
        } else if self.pdf_objects.obj_obj_is_stream(n, &self.pdf_memory) > 0 {
            self.pdf_print(s)?;
        } else {
            self.pdf_print(s)?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        };
        if self.pdf_objects.obj_obj_is_stream(n, &self.pdf_memory) > 0 {
            self.pdf_end_stream()?;
        } else {
            self.pdf_end_obj()?;
        };
        self.strings.flush_str(s);
        Ok(())
    }

    /// Write an image.
    ///
    /// §785
    pub fn pdf_write_image(&mut self, mut n: i32) -> Result<(), Exit> {
        self.pdf_begin_dict(n, 0)?;
        if self.pdf_objects.obj_ximage_attr(n, &self.pdf_memory) != 0 {
            self.pdf_print_toks_ln(
                self.pdf_objects.obj_ximage_attr(n, &self.pdf_memory),
            )?;
            self.memory
                .delete_token_ref(self.pdf_objects.obj_ximage_attr(n, &self.pdf_memory));
            self.pdf_objects.set_obj_ximage_attr(n, Pointer(0), &mut self.pdf_memory);
        }
        if self.pdf_output.fixed_pdf_draftmode == 0 {
            self.write_image(self.pdf_objects.obj_ximage_data(n, &self.pdf_memory));
        }
        self.delete_image(self.pdf_objects.obj_ximage_data(n, &self.pdf_memory));
        Ok(())
    }

    /// Prints a rect spec.
    ///
    /// §792
    pub fn pdf_print_rect_spec(&mut self, mut r: Pointer) -> Result<(), Exit> {
        self.pdf_print_mag_bp(self.pdf_page.pdf_x(self.memory.pdf_left(r)))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        })[self.pdf_output.pdf_ptr as usize] = 32;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_mag_bp(self.pdf_page.pdf_origin_v - self.memory.pdf_bottom(r))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        })[self.pdf_output.pdf_ptr as usize] = 32;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_mag_bp(self.pdf_page.pdf_x(self.memory.pdf_right(r)))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        })[self.pdf_output.pdf_ptr as usize] = 32;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_mag_bp(self.pdf_page.pdf_origin_v - self.memory.pdf_top(r))?;
        Ok(())
    }

    /// Output an [`hlist_node`] box.
    ///
    /// The implementation of procedure `pdf_hlist_out` is similar to [`hlist_out`].
    ///
    /// §736
    ///
    /// [`hlist_node`]: crate::memory::nodes::HLIST_NODE
    /// [`hlist_out`]: crate::Tex::hlist_out
    pub fn pdf_hlist_out(&mut self) -> Result<(), Exit> {
        let mut base_line: Scaled = Scaled(0);
        let mut left_edge: Scaled = Scaled(0);
        let mut save_h: Scaled = Scaled(0);
        let mut this_box: Pointer = Pointer(0);
        let mut g_order: i32 = 0;
        let mut g_sign: GlueSign = GlueSign(0);
        let mut p: Pointer = Pointer(0);
        let mut leader_box: Pointer = Pointer(0);
        let mut leader_wd: Scaled = Scaled(0);
        let mut lx: Scaled = Scaled(0);
        let mut outer_doing_leaders: bool = false;
        let mut edge: Scaled = Scaled(0);
        let mut prev_p: Pointer = Pointer(0);
        let mut glue_temp: f64 = 0.0;
        let mut cur_glue: f64 = 0.0;
        let mut cur_g: Scaled = Scaled(0);
        let mut i: i32 = 0;
        cur_g = Scaled(0);
        cur_glue = 0.0;
        this_box = self.memory.temp_ptr;
        g_order = self.memory.glue_order(this_box);
        g_sign = self.memory.glue_sign(this_box);
        p = self.memory.list_ptr(this_box);
        self.dvi.cur_s += 1;
        base_line = self.dvi.cur_v;
        prev_p = this_box + LIST_OFFSET;
        if self.etex.etex_ex() {
            self.memory.temp_ptr = self.get_avail()?;
            self.memory.set_info(self.memory.temp_ptr, BEFORE);
            self.memory.set_link(self.memory.temp_ptr, self.etex.lr_ptr);
            self.etex.lr_ptr = self.memory.temp_ptr;
            if self.memory.box_lr(this_box) == DLIST {
                if self.etex.cur_dir == RIGHT_TO_LEFT {
                    self.etex.cur_dir = LEFT_TO_RIGHT;
                    self.dvi.cur_h -= self.memory.width(this_box);
                } else {
                    self.memory.set_subtype(this_box, 0);
                };
            }
            if self.etex.cur_dir == RIGHT_TO_LEFT
                && self.memory.box_lr(this_box) != REVERSED
            {
                save_h = self.dvi.cur_h;
                self.memory.temp_ptr = p;
                p = self.new_kern(Scaled(0))?;
                self.memory.set_link(prev_p, p);
                self.dvi.cur_h = Scaled(0);
                let t0 = self.reverse(this_box, Pointer(0), &mut cur_g, &mut cur_glue)?;
                self.memory.set_link(p, t0);
                self.memory.set_width(p, -self.dvi.cur_h);
                self.dvi.cur_h = save_h;
                self.memory.set_subtype(this_box, 1);
            }
        }
        left_edge = self.dvi.cur_h;
        for i1 in 1..=self.extensions.pdf_link_stack_ptr {
            i = i1;
            self.pdfassert(
                self
                    .memory
                    .pdf_width(
                        self.extensions.pdf_link_stack[(i - 1) as usize].link_node,
                    ) == -1073741824,
            );
            if self.extensions.pdf_link_stack[(i - 1) as usize].nesting_level
                == self.dvi.cur_s && self.extensions.gen_running_link
            {
                self.append_link(this_box, left_edge, base_line, i)?;
            }
        }
        while p != 0 {
            'l21_loop: loop {
                if self.memory.is_char_node(p) {
                    loop {
                        self.dvi.f = InternalFontNumber(self.memory.type_(p).0);
                        self.dvi.c = self.memory.subtype(p);
                        if self.fonts.is_valid_char(self.dvi.c, &self.dvi) {
                            if self.pdf_fonts.pdf_font_type[self.dvi.f.index()] as i32
                                == NEW_FONT_TYPE
                            {
                                self.do_vf(self.dvi.f)?;
                            }
                            if self.pdf_fonts.pdf_font_type[self.dvi.f.index()] as i32
                                == VIRTUAL_FONT_TYPE
                            {
                                self.do_vf_packet(self.dvi.f, self.dvi.c)?;
                            } else {
                                self.pdf_begin_string(self.dvi.f)?;
                                self.pdf_print_char(self.dvi.f, self.dvi.c)?;
                                self.adv_char_width(self.dvi.f, self.dvi.c)?;
                            };
                        } else {
                            self.char_warning(self.dvi.f, self.dvi.c);
                        };
                        self.dvi.cur_h
                            += Scaled(
                                self
                                    .fonts
                                    .font_info[(self.fonts.width_base[self.dvi.f.index()]
                                        + self
                                            .fonts
                                            .font_info[(self.fonts.char_base[self.dvi.f.index()]
                                                + self.dvi.c) as usize]
                                            .qqqq_b0()) as usize]
                                    .int(),
                            );
                        prev_p = self.memory.link(prev_p);
                        p = self.memory.link(p);
                        if !self.memory.is_char_node(p) {
                            break;
                        }
                    };
                } else {
                    'l15: {
                        'l13: {
                            'l14: {
                                match self.memory.type_(p) {
                                    HLIST_NODE | VLIST_NODE => {
                                        if self.memory.list_ptr(p) == 0 {
                                            self.dvi.cur_h += self.memory.width(p);
                                        } else {
                                            self.dvi.cur_v = base_line + self.memory.shift_amount(p);
                                            self.memory.temp_ptr = p;
                                            edge = self.dvi.cur_h + self.memory.width(p);
                                            if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                self.dvi.cur_h = edge;
                                            }
                                            if self.memory.type_(p) == VLIST_NODE {
                                                self.pdf_vlist_out()?;
                                            } else {
                                                self.pdf_hlist_out()?;
                                            };
                                            self.dvi.cur_h = edge;
                                            self.dvi.cur_v = base_line;
                                        };
                                    }
                                    RULE_NODE => {
                                        self.dvi.rule_ht = self.memory.height(p);
                                        self.dvi.rule_dp = self.memory.depth(p);
                                        self.dvi.rule_wd = self.memory.width(p);
                                        break 'l14;
                                    }
                                    WHATSIT_NODE => {
                                        match self.memory.subtype(p) {
                                            7 | 8 => {
                                                self.pdf_out_literal(p)?;
                                            }
                                            40 => {
                                                self.pdf_out_colorstack(p)?;
                                            }
                                            41 => {
                                                self.pdf_out_setmatrix(p)?;
                                            }
                                            42 => {
                                                self.pdf_out_save(p)?;
                                            }
                                            43 => {
                                                self.pdf_out_restore(p)?;
                                            }
                                            10 => {
                                                self.pdf_objects.pdf_append_list_arg = self
                                                    .memory
                                                    .pdf_obj_objnum(p.0);
                                                self.extensions.pdf_obj_list = self
                                                    .append_ptr(
                                                        self.extensions.pdf_obj_list,
                                                        self.pdf_objects.pdf_append_list_arg,
                                                    )?;
                                            }
                                            12 => {
                                                self.dvi.cur_v = base_line;
                                                edge = self.dvi.cur_h;
                                                self.out_form(p)?;
                                                self.dvi.cur_h = edge + self.memory.pdf_width(p);
                                                self.dvi.cur_v = base_line;
                                            }
                                            14 => {
                                                self.dvi.cur_v = base_line + self.memory.pdf_depth(p);
                                                edge = self.dvi.cur_h;
                                                self.out_image(p)?;
                                                self.dvi.cur_h = edge + self.memory.pdf_width(p);
                                                self.dvi.cur_v = base_line;
                                            }
                                            15 => {
                                                self.do_annot(p, this_box, left_edge, base_line)?;
                                            }
                                            16 => {
                                                self.do_link(p, this_box, left_edge, base_line)?;
                                            }
                                            17 => {
                                                self.end_link()?;
                                            }
                                            19 => {
                                                self.do_dest(p, this_box, left_edge, base_line)?;
                                            }
                                            20 => {
                                                self.do_thread(p, this_box, left_edge, base_line)?;
                                            }
                                            21 => {
                                                return Err(
                                                    Exit::PdfError(StrNumber(1836), StrNumber(1945)),
                                                );
                                            }
                                            22 => {
                                                return Err(
                                                    Exit::PdfError(StrNumber(1836), StrNumber(1946)),
                                                );
                                            }
                                            23 => {
                                                self.extensions.pdf_last_x_pos = self.dvi.cur_h.0;
                                                if self.extensions.is_shipping_page {
                                                    self.extensions.pdf_last_y_pos = (self
                                                        .extensions
                                                        .cur_page_height - self.dvi.cur_v)
                                                        .0;
                                                } else {
                                                    self.extensions.pdf_last_y_pos = (self
                                                        .extensions
                                                        .pdf_xform_height + self.extensions.pdf_xform_depth
                                                        - self.dvi.cur_v)
                                                        .0;
                                                };
                                            }
                                            SPECIAL_NODE | 4 => {
                                                self.pdf_special(p)?;
                                            }
                                            36 => {
                                                self.extensions.pdf_snapx_refpos = self.dvi.cur_h.0;
                                                self.extensions.pdf_snapy_refpos = self.dvi.cur_v.0;
                                            }
                                            38 | 37 => {}
                                            45 => {
                                                self.extensions.gen_faked_interword_space = true;
                                            }
                                            46 => {
                                                self.extensions.gen_faked_interword_space = false;
                                            }
                                            47 => {
                                                self.pdf_insert_fake_space()?;
                                            }
                                            48 => {
                                                self.extensions.gen_running_link = false;
                                            }
                                            49 => {
                                                self.extensions.gen_running_link = true;
                                            }
                                            _ => {
                                                self.out_what(p)?;
                                            }
                                        };
                                    }
                                    GLUE_NODE => {
                                        self.dvi.g = self.memory.llink(p);
                                        self.dvi.rule_wd = self.memory.width(self.dvi.g) - cur_g;
                                        if g_sign != NORMAL {
                                            if g_sign == STRETCHING {
                                                if self.memory.type_(self.dvi.g).0 == g_order {
                                                    cur_glue = cur_glue
                                                        + self.memory.stretch(self.dvi.g).0 as f64;
                                                    glue_temp = self.memory.glue_set(this_box) * cur_glue;
                                                    if glue_temp > 1000000000.0 {
                                                        glue_temp = 1000000000.0;
                                                    } else if glue_temp < -1000000000.0 {
                                                        glue_temp = -1000000000.0;
                                                    }
                                                    cur_g = Scaled(round(glue_temp));
                                                }
                                            } else if self.memory.subtype(self.dvi.g) == g_order {
                                                cur_glue = cur_glue
                                                    - self.memory.shrink(self.dvi.g).0 as f64;
                                                glue_temp = self.memory.glue_set(this_box) * cur_glue;
                                                if glue_temp > 1000000000.0 {
                                                    glue_temp = 1000000000.0;
                                                } else if glue_temp < -1000000000.0 {
                                                    glue_temp = -1000000000.0;
                                                }
                                                cur_g = Scaled(round(glue_temp));
                                            }
                                        }
                                        self.dvi.rule_wd += cur_g;
                                        if self.etex.etex_ex() {
                                            if g_sign == STRETCHING
                                                && self.memory.type_(self.dvi.g).0 == g_order
                                                || g_sign == SHRINKING
                                                    && self.memory.subtype(self.dvi.g) == g_order
                                            {
                                                if self.memory.glue_ref_count(self.dvi.g) == 0 {
                                                    self.memory.free_node(self.dvi.g, GLUE_SPEC_SIZE);
                                                } else {
                                                    self.memory
                                                        .set_glue_ref_count(
                                                            self.dvi.g,
                                                            self.memory.glue_ref_count(self.dvi.g) - 1,
                                                        );
                                                };
                                                if self.memory.subtype(p) < A_LEADERS {
                                                    self.memory.set_type(p, KERN_NODE);
                                                    self.memory.set_width(p, self.dvi.rule_wd);
                                                } else {
                                                    self.dvi.g = self.get_node(GLUE_SPEC_SIZE)?;
                                                    self.memory.set_type(self.dvi.g, Type(4));
                                                    self.memory.set_subtype(self.dvi.g, 4);
                                                    self.memory.set_width(self.dvi.g, self.dvi.rule_wd);
                                                    self.memory.set_stretch(self.dvi.g, Scaled(0));
                                                    self.memory.set_shrink(self.dvi.g, Scaled(0));
                                                    self.memory.set_llink(p, self.dvi.g);
                                                };
                                            }
                                        }
                                        if self.memory.subtype(p) >= A_LEADERS {
                                            leader_box = self.memory.rlink(p);
                                            if self.memory.type_(leader_box) == RULE_NODE {
                                                self.dvi.rule_ht = self.memory.height(leader_box);
                                                self.dvi.rule_dp = self.memory.depth(leader_box);
                                                break 'l14;
                                            }
                                            leader_wd = self.memory.width(leader_box);
                                            if leader_wd > 0 && self.dvi.rule_wd > 0 {
                                                self.dvi.rule_wd += 10;
                                                if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                    self.dvi.cur_h -= 10;
                                                }
                                                edge = self.dvi.cur_h + self.dvi.rule_wd;
                                                lx = Scaled(0);
                                                if self.memory.subtype(p) == A_LEADERS {
                                                    save_h = self.dvi.cur_h;
                                                    self.dvi.cur_h = left_edge
                                                        + leader_wd * ((self.dvi.cur_h - left_edge) / leader_wd);
                                                    if self.dvi.cur_h < save_h {
                                                        self.dvi.cur_h += leader_wd;
                                                    }
                                                } else {
                                                    self.dvi.lq = self.dvi.rule_wd / leader_wd;
                                                    self.dvi.lr = self.dvi.rule_wd.0 % leader_wd.0;
                                                    if self.memory.subtype(p) == C_LEADERS {
                                                        self.dvi.cur_h += Scaled(self.dvi.lr / 2);
                                                    } else {
                                                        lx = Scaled(self.dvi.lr / (self.dvi.lq + 1));
                                                        self.dvi.cur_h
                                                            += (Scaled(self.dvi.lr) - (self.dvi.lq - 1) * lx) / 2;
                                                    };
                                                };
                                                while self.dvi.cur_h + leader_wd <= edge {
                                                    self.dvi.cur_v = base_line
                                                        + self.memory.shift_amount(leader_box);
                                                    save_h = self.dvi.cur_h;
                                                    self.memory.temp_ptr = leader_box;
                                                    if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                        self.dvi.cur_h += leader_wd;
                                                    }
                                                    outer_doing_leaders = self.dvi.doing_leaders;
                                                    self.dvi.doing_leaders = true;
                                                    if self.memory.type_(leader_box) == VLIST_NODE {
                                                        self.pdf_vlist_out()?;
                                                    } else {
                                                        self.pdf_hlist_out()?;
                                                    };
                                                    self.dvi.doing_leaders = outer_doing_leaders;
                                                    self.dvi.cur_v = base_line;
                                                    self.dvi.cur_h = save_h + leader_wd + lx;
                                                }
                                                if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                    self.dvi.cur_h = edge;
                                                } else {
                                                    self.dvi.cur_h = edge - 10;
                                                };
                                                break 'l15;
                                            }
                                        }
                                        break 'l13;
                                    }
                                    MARGIN_KERN_NODE | KERN_NODE => {
                                        self.dvi.cur_h += self.memory.width(p);
                                    }
                                    MATH_NODE => {
                                        if self.etex.etex_ex() {
                                            if odd(self.memory.subtype(p)) {
                                                if self.memory.info(self.etex.lr_ptr)
                                                    == self.memory.end_lr_type(p)
                                                {
                                                    self.memory.temp_ptr = self.etex.lr_ptr;
                                                    self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                                                    self.memory
                                                        .set_link(self.memory.temp_ptr, self.memory.avail);
                                                    self.memory.avail = self.memory.temp_ptr;
                                                    self.memory.dyn_used -= 1;
                                                } else if self.memory.subtype(p) > L_CODE {
                                                    self.etex.lr_problems += 1;
                                                }
                                            } else {
                                                self.memory.temp_ptr = self.get_avail()?;
                                                self.memory
                                                    .set_info(self.memory.temp_ptr, self.memory.end_lr_type(p));
                                                self.memory
                                                    .set_link(self.memory.temp_ptr, self.etex.lr_ptr);
                                                self.etex.lr_ptr = self.memory.temp_ptr;
                                                if self.memory.lr_dir(p) != self.etex.cur_dir {
                                                    save_h = self.dvi.cur_h;
                                                    self.memory.temp_ptr = self.memory.link(p);
                                                    self.dvi.rule_wd = self.memory.width(p);
                                                    self.memory.free_node(p, SMALL_NODE_SIZE);
                                                    self.etex.cur_dir = 1 - self.etex.cur_dir;
                                                    p = self.new_edge(self.etex.cur_dir, self.dvi.rule_wd)?;
                                                    self.memory.set_link(prev_p, p);
                                                    self.dvi.cur_h = self.dvi.cur_h - left_edge
                                                        + self.dvi.rule_wd;
                                                    let t4 = {
                                                        let t2 = self.new_edge(1 - self.etex.cur_dir, Scaled(0))?;
                                                        let r3 = self
                                                            .reverse(this_box, t2, &mut cur_g, &mut cur_glue);
                                                        r3?
                                                    };
                                                    self.memory.set_link(p, t4);
                                                    self.memory.set_edge_dist(p, self.dvi.cur_h);
                                                    self.etex.cur_dir = 1 - self.etex.cur_dir;
                                                    self.dvi.cur_h = save_h;
                                                    continue 'l21_loop;
                                                }
                                            };
                                            self.memory.set_type(p, KERN_NODE);
                                        }
                                        self.dvi.cur_h += self.memory.width(p);
                                    }
                                    LIGATURE_NODE => {
                                        self.memory.mem[4999987] = self.memory.mem[(p + 1).index()];
                                        self.memory.set_link(Pointer(4999987), self.memory.link(p));
                                        p = Pointer(4999987);
                                        continue 'l21_loop;
                                    }
                                    EDGE_NODE => {
                                        self.dvi.cur_h += self.memory.width(p);
                                        left_edge = self.dvi.cur_h + self.memory.edge_dist(p);
                                        self.etex.cur_dir = self.memory.subtype(p);
                                    }
                                    _ => {}
                                };
                                break 'l15;
                            };
                            if self.dvi.rule_ht == -1073741824 {
                                self.dvi.rule_ht = self.memory.height(this_box);
                            }
                            if self.dvi.rule_dp == -1073741824 {
                                self.dvi.rule_dp = self.memory.depth(this_box);
                            }
                            self.dvi.rule_ht += self.dvi.rule_dp;
                            if self.dvi.rule_ht > 0 && self.dvi.rule_wd > 0 {
                                self.dvi.cur_v = base_line + self.dvi.rule_dp;
                                self.pdf_set_rule(
                                    self.dvi.cur_h,
                                    self.dvi.cur_v,
                                    self.dvi.rule_wd,
                                    self.dvi.rule_ht,
                                )?;
                                self.dvi.cur_v = base_line;
                            }
                        };
                        self.dvi.cur_h += self.dvi.rule_wd;
                    };
                    prev_p = p;
                    p = self.memory.link(p);
                };
                break 'l21_loop;
            };
        }
        if self.etex.etex_ex() {
            while self.memory.info(self.etex.lr_ptr) != BEFORE {
                if self.memory.info(self.etex.lr_ptr) > L_CODE {
                    self.etex.lr_problems += 10000;
                }
                self.memory.temp_ptr = self.etex.lr_ptr;
                self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                self.memory.set_link(self.memory.temp_ptr, self.memory.avail);
                self.memory.avail = self.memory.temp_ptr;
                self.memory.dyn_used -= 1;
            }
            self.memory.temp_ptr = self.etex.lr_ptr;
            self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
            self.memory.set_link(self.memory.temp_ptr, self.memory.avail);
            self.memory.avail = self.memory.temp_ptr;
            self.memory.dyn_used -= 1;
            if self.memory.box_lr(this_box) == DLIST {
                self.etex.cur_dir = RIGHT_TO_LEFT;
            }
        }
        self.dvi.cur_s -= 1;
        Ok(())
    }

    /// Output a `pdf_vlist_node` box.
    ///
    /// The `pdf_vlist_out` routine is similar to [`pdf_hlist_out`], but a bit simpler.
    ///
    /// §745
    ///
    /// [`pdf_hlist_out`]: crate::Tex::pdf_hlist_out
    pub fn pdf_vlist_out(&mut self) -> Result<(), Exit> {
        let mut left_edge: Scaled = Scaled(0);
        let mut top_edge: Scaled = Scaled(0);
        let mut save_v: Scaled = Scaled(0);
        let mut this_box: Pointer = Pointer(0);
        let mut g_order: i32 = 0;
        let mut g_sign: GlueSign = GlueSign(0);
        let mut p: Pointer = Pointer(0);
        let mut leader_box: Pointer = Pointer(0);
        let mut leader_ht: Scaled = Scaled(0);
        let mut lx: Scaled = Scaled(0);
        let mut outer_doing_leaders: bool = false;
        let mut edge: Scaled = Scaled(0);
        let mut glue_temp: f64 = 0.0;
        let mut cur_glue: f64 = 0.0;
        let mut cur_g: Scaled = Scaled(0);
        cur_g = Scaled(0);
        cur_glue = 0.0;
        this_box = self.memory.temp_ptr;
        g_order = self.memory.glue_order(this_box);
        g_sign = self.memory.glue_sign(this_box);
        p = self.memory.list_ptr(this_box);
        self.dvi.cur_s += 1;
        left_edge = self.dvi.cur_h;
        self.dvi.cur_v -= self.memory.height(this_box);
        top_edge = self.dvi.cur_v;
        if self.extensions.last_thread != 0
            && self.extensions.pdf_thread_dp == -1073741824
            && self.extensions.pdf_thread_level == self.dvi.cur_s
        {
            self.append_thread(
                this_box,
                left_edge,
                top_edge + self.memory.height(this_box),
            )?;
        }
        while p != 0 {
            'l15: {
                if self.memory.is_char_node(p) {
                    return Err(Exit::Confusion(StrNumber(1124)));
                } else {
                    'l13: {
                        'l14: {
                            match self.memory.type_(p) {
                                HLIST_NODE | VLIST_NODE => {
                                    if self.memory.list_ptr(p) == 0 {
                                        self.dvi.cur_v = self.dvi.cur_v + self.memory.height(p)
                                            + self.memory.depth(p);
                                    } else {
                                        self.dvi.cur_v += self.memory.height(p);
                                        save_v = self.dvi.cur_v;
                                        if self.etex.cur_dir == RIGHT_TO_LEFT {
                                            self.dvi.cur_h = left_edge - self.memory.shift_amount(p);
                                        } else {
                                            self.dvi.cur_h = left_edge + self.memory.shift_amount(p);
                                        };
                                        self.memory.temp_ptr = p;
                                        if self.memory.type_(p) == VLIST_NODE {
                                            self.pdf_vlist_out()?;
                                        } else {
                                            self.pdf_hlist_out()?;
                                        };
                                        self.dvi.cur_v = save_v + self.memory.depth(p);
                                        self.dvi.cur_h = left_edge;
                                    };
                                }
                                RULE_NODE => {
                                    self.dvi.rule_ht = self.memory.height(p);
                                    self.dvi.rule_dp = self.memory.depth(p);
                                    self.dvi.rule_wd = self.memory.width(p);
                                    break 'l14;
                                }
                                WHATSIT_NODE => {
                                    match self.memory.subtype(p) {
                                        7 | 8 => {
                                            self.pdf_out_literal(p)?;
                                        }
                                        40 => {
                                            self.pdf_out_colorstack(p)?;
                                        }
                                        41 => {
                                            self.pdf_out_setmatrix(p)?;
                                        }
                                        42 => {
                                            self.pdf_out_save(p)?;
                                        }
                                        43 => {
                                            self.pdf_out_restore(p)?;
                                        }
                                        10 => {
                                            self.pdf_objects.pdf_append_list_arg = self
                                                .memory
                                                .pdf_obj_objnum(p.0);
                                            self.extensions.pdf_obj_list = self
                                                .append_ptr(
                                                    self.extensions.pdf_obj_list,
                                                    self.pdf_objects.pdf_append_list_arg,
                                                )?;
                                        }
                                        12 => {
                                            self.dvi.cur_v += self.memory.pdf_height(p);
                                            save_v = self.dvi.cur_v;
                                            self.dvi.cur_h = left_edge;
                                            self.out_form(p)?;
                                            self.dvi.cur_v = save_v + self.memory.pdf_depth(p);
                                            self.dvi.cur_h = left_edge;
                                        }
                                        14 => {
                                            self.dvi.cur_v = self.dvi.cur_v + self.memory.pdf_height(p)
                                                + self.memory.pdf_depth(p);
                                            save_v = self.dvi.cur_v;
                                            self.dvi.cur_h = left_edge;
                                            self.out_image(p)?;
                                            self.dvi.cur_v = save_v;
                                            self.dvi.cur_h = left_edge;
                                        }
                                        15 => {
                                            self.do_annot(
                                                p,
                                                this_box,
                                                left_edge,
                                                top_edge + self.memory.height(this_box),
                                            )?;
                                        }
                                        16 => {
                                            return Err(
                                                Exit::PdfError(StrNumber(1836), StrNumber(1943)),
                                            );
                                        }
                                        17 => {
                                            return Err(
                                                Exit::PdfError(StrNumber(1836), StrNumber(1944)),
                                            );
                                        }
                                        19 => {
                                            self.do_dest(
                                                p,
                                                this_box,
                                                left_edge,
                                                top_edge + self.memory.height(this_box),
                                            )?;
                                        }
                                        20 | 21 => {
                                            self.do_thread(
                                                p,
                                                this_box,
                                                left_edge,
                                                top_edge + self.memory.height(this_box),
                                            )?;
                                        }
                                        22 => {
                                            self.end_thread()?;
                                        }
                                        23 => {
                                            self.extensions.pdf_last_x_pos = self.dvi.cur_h.0;
                                            if self.extensions.is_shipping_page {
                                                self.extensions.pdf_last_y_pos = (self
                                                    .extensions
                                                    .cur_page_height - self.dvi.cur_v)
                                                    .0;
                                            } else {
                                                self.extensions.pdf_last_y_pos = (self
                                                    .extensions
                                                    .pdf_xform_height + self.extensions.pdf_xform_depth
                                                    - self.dvi.cur_v)
                                                    .0;
                                            };
                                        }
                                        SPECIAL_NODE | 4 => {
                                            self.pdf_special(p)?;
                                        }
                                        36 => {
                                            self.extensions.pdf_snapx_refpos = self.dvi.cur_h.0;
                                            self.extensions.pdf_snapy_refpos = self.dvi.cur_v.0;
                                        }
                                        38 => {
                                            self.do_snapy_comp(p, this_box)?;
                                        }
                                        37 => {
                                            self.extensions
                                                .do_snapy(p, &mut self.dvi, &mut self.memory)?;
                                        }
                                        45 => {
                                            self.extensions.gen_faked_interword_space = true;
                                        }
                                        46 => {
                                            self.extensions.gen_faked_interword_space = false;
                                        }
                                        47 => {
                                            self.pdf_insert_fake_space()?;
                                        }
                                        48 => {
                                            self.extensions.gen_running_link = false;
                                        }
                                        49 => {
                                            self.extensions.gen_running_link = true;
                                        }
                                        _ => {
                                            self.out_what(p)?;
                                        }
                                    };
                                }
                                GLUE_NODE => {
                                    self.dvi.g = self.memory.llink(p);
                                    self.dvi.rule_ht = self.memory.width(self.dvi.g) - cur_g;
                                    if g_sign != NORMAL {
                                        if g_sign == STRETCHING {
                                            if self.memory.type_(self.dvi.g).0 == g_order {
                                                cur_glue = cur_glue
                                                    + self.memory.stretch(self.dvi.g).0 as f64;
                                                glue_temp = self.memory.glue_set(this_box) * cur_glue;
                                                if glue_temp > 1000000000.0 {
                                                    glue_temp = 1000000000.0;
                                                } else if glue_temp < -1000000000.0 {
                                                    glue_temp = -1000000000.0;
                                                }
                                                cur_g = Scaled(round(glue_temp));
                                            }
                                        } else if self.memory.subtype(self.dvi.g) == g_order {
                                            cur_glue = cur_glue
                                                - self.memory.shrink(self.dvi.g).0 as f64;
                                            glue_temp = self.memory.glue_set(this_box) * cur_glue;
                                            if glue_temp > 1000000000.0 {
                                                glue_temp = 1000000000.0;
                                            } else if glue_temp < -1000000000.0 {
                                                glue_temp = -1000000000.0;
                                            }
                                            cur_g = Scaled(round(glue_temp));
                                        }
                                    }
                                    self.dvi.rule_ht += cur_g;
                                    if self.memory.subtype(p) >= A_LEADERS {
                                        leader_box = self.memory.rlink(p);
                                        if self.memory.type_(leader_box) == RULE_NODE {
                                            self.dvi.rule_wd = self.memory.width(leader_box);
                                            self.dvi.rule_dp = Scaled(0);
                                            break 'l14;
                                        }
                                        leader_ht = self.memory.height(leader_box)
                                            + self.memory.depth(leader_box);
                                        if leader_ht > 0 && self.dvi.rule_ht > 0 {
                                            self.dvi.rule_ht += 10;
                                            edge = self.dvi.cur_v + self.dvi.rule_ht;
                                            lx = Scaled(0);
                                            if self.memory.subtype(p) == A_LEADERS {
                                                save_v = self.dvi.cur_v;
                                                self.dvi.cur_v = top_edge
                                                    + leader_ht * ((self.dvi.cur_v - top_edge) / leader_ht);
                                                if self.dvi.cur_v < save_v {
                                                    self.dvi.cur_v += leader_ht;
                                                }
                                            } else {
                                                self.dvi.lq = self.dvi.rule_ht / leader_ht;
                                                self.dvi.lr = self.dvi.rule_ht.0 % leader_ht.0;
                                                if self.memory.subtype(p) == C_LEADERS {
                                                    self.dvi.cur_v += Scaled(self.dvi.lr / 2);
                                                } else {
                                                    lx = Scaled(self.dvi.lr / (self.dvi.lq + 1));
                                                    self.dvi.cur_v
                                                        += (Scaled(self.dvi.lr) - (self.dvi.lq - 1) * lx) / 2;
                                                };
                                            };
                                            while self.dvi.cur_v + leader_ht <= edge {
                                                if self.etex.cur_dir == RIGHT_TO_LEFT {
                                                    self.dvi.cur_h = left_edge
                                                        - self.memory.shift_amount(leader_box);
                                                } else {
                                                    self.dvi.cur_h = left_edge
                                                        + self.memory.shift_amount(leader_box);
                                                };
                                                self.dvi.cur_v += self.memory.height(leader_box);
                                                save_v = self.dvi.cur_v;
                                                self.memory.temp_ptr = leader_box;
                                                outer_doing_leaders = self.dvi.doing_leaders;
                                                self.dvi.doing_leaders = true;
                                                if self.memory.type_(leader_box) == VLIST_NODE {
                                                    self.pdf_vlist_out()?;
                                                } else {
                                                    self.pdf_hlist_out()?;
                                                };
                                                self.dvi.doing_leaders = outer_doing_leaders;
                                                self.dvi.cur_h = left_edge;
                                                self.dvi.cur_v = save_v - self.memory.height(leader_box)
                                                    + leader_ht + lx;
                                            }
                                            self.dvi.cur_v = edge - 10;
                                            break 'l15;
                                        }
                                    }
                                    break 'l13;
                                }
                                KERN_NODE => {
                                    self.dvi.cur_v += self.memory.width(p);
                                }
                                _ => {}
                            };
                            break 'l15;
                        };
                        if self.dvi.rule_wd == -1073741824 {
                            self.dvi.rule_wd = self.memory.width(this_box);
                        }
                        self.dvi.rule_ht += self.dvi.rule_dp;
                        self.dvi.cur_v += self.dvi.rule_ht;
                        if self.dvi.rule_ht > 0 && self.dvi.rule_wd > 0 {
                            if self.etex.cur_dir == RIGHT_TO_LEFT {
                                self.dvi.cur_h -= self.dvi.rule_wd;
                            }
                            self.pdf_set_rule(
                                self.dvi.cur_h,
                                self.dvi.cur_v,
                                self.dvi.rule_wd,
                                self.dvi.rule_ht,
                            )?;
                            self.dvi.cur_h = left_edge;
                        }
                        break 'l15;
                    };
                    self.dvi.cur_v += self.dvi.rule_ht;
                };
            };
            p = self.memory.link(p);
        }
        self.dvi.cur_s -= 1;
        Ok(())
    }

    /// `fix_pdfoutput` freezes [`pdfoutput`] when something has been written to
    /// the output.
    ///
    /// §754
    ///
    /// [`pdfoutput`]: crate::pdf::output::PdfOutput
    pub fn fix_pdfoutput(&mut self) -> Result<(), Exit> {
        if !self.pdf_output.fixed_pdfoutput_set {
            self.pdf_output.fixed_pdfoutput = self.equivalents.pdf_output();
            self.pdf_output.fixed_pdfoutput_set = true;
        } else if self.pdf_output.fixed_pdfoutput != self.equivalents.pdf_output() {
            return Err(Exit::PdfError(StrNumber(1004), StrNumber(1125)));
        }
        if self.pdf_output.fixed_pdfoutput_set {
            self.pdf_output.fix_pdf_draftmode(&mut self.equivalents)?;
        }
        Ok(())
    }

    /// Output the box `p`.
    ///
    /// `pdf_ship_out` is used instead of [`ship_out`] to shipout a box to PDF
    /// output. If `shipping_page` is not set then the output will be a Form object,
    /// otherwise it will be a Page object.
    ///
    /// §757
    ///
    /// [`ship_out`]: crate::Tex::ship_out
    pub fn pdf_ship_out(
        &mut self,
        mut p: Pointer,
        mut shipping_page: bool,
    ) -> Result<(), Exit> {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut s: PoolPointer = PoolPointer(0);
        let mut mediabox_given: bool = false;
        let mut save_font_list: Pointer = Pointer(0);
        let mut save_obj_list: Pointer = Pointer(0);
        let mut save_ximage_list: Pointer = Pointer(0);
        let mut save_xform_list: Pointer = Pointer(0);
        let mut save_image_procset: i32 = 0;
        let mut save_text_procset: i32 = 0;
        let mut pdf_last_resources: i32 = 0;
        'l30: {
            if self.equivalents.tracing_output() > 0 {
                self.printer
                    .print_nl(StrNumber(347), &mut self.equivalents, &mut self.strings);
                self.printer.print_ln();
                self.printer.print(980, &mut self.equivalents, &mut self.strings);
            }
            if !self.pdf_output.init_pdf_output {
                self.check_pdfversion()?;
                self.prepare_mag()?;
                self.pdf_page.fixed_decimal_digits = fix_int(
                    self.equivalents.pdf_decimal_digits(),
                    0,
                    4,
                );
                self.pdf_page.min_bp_val = self
                    .pdf_output
                    .divide_scaled(
                        self.pdf_output.one_hundred_bp,
                        Scaled(
                            self
                                .pdf_output
                                .ten_pow[(self.pdf_page.fixed_decimal_digits + 2) as usize],
                        ),
                        0,
                    )?;
                if self.equivalents.pdf_pk_resolution() == 0 {
                    self.equivalents.set_pdf_pk_resolution(self.extensions.pk_dpi);
                }
                self.pdf_page.fixed_pk_resolution = fix_int(
                    self.equivalents.pdf_pk_resolution(),
                    72,
                    8000,
                );
                self.pdf_page.pk_scale_factor = self
                    .pdf_output
                    .divide_scaled(
                        Scaled(72),
                        Scaled(self.pdf_page.fixed_pk_resolution),
                        5 + self.pdf_page.fixed_decimal_digits,
                    )?
                    .0;
                self.set_job_id(
                    self.equivalents.year(),
                    self.equivalents.month(),
                    self.equivalents.day(),
                    self.equivalents.time(),
                );
                if self.equivalents.pdf_unique_resname() > 0
                    && self.pdf_fonts.pdf_resname_prefix == 0
                {
                    self.pdf_fonts.pdf_resname_prefix = StrNumber(
                        self.get_resname_prefix(),
                    );
                }
                self.pdf_output.init_pdf_output = true;
            }
            self.extensions.is_shipping_page = shipping_page;
            if shipping_page {
                if self.printer.term_offset > MAX_PRINT_LINE - 9 {
                    self.printer.print_ln();
                } else if self.printer.term_offset > 0 || self.printer.file_offset > 0 {
                    self.printer
                        .print_char(32, &mut self.equivalents, &mut self.strings);
                }
                self.printer.print_char(91, &mut self.equivalents, &mut self.strings);
                j = 9;
                while self.equivalents.count(j) == 0 && j > 0 {
                    j -= 1;
                }
                for i0 in 0..=j {
                    k = i0;
                    self.printer
                        .print_int(
                            self.equivalents.count(k),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    if k < j {
                        self.printer
                            .print_char(46, &mut self.equivalents, &mut self.strings);
                    }
                }
                self.printer.term_out.flush();
            }
            if self.equivalents.tracing_output() > 0 {
                if shipping_page {
                    self.printer
                        .print_char(93, &mut self.equivalents, &mut self.strings);
                }
                self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
                self.show_box(p)?;
                self.equivalents
                    .end_diagnostic(true, &mut self.printer, &mut self.strings);
            }
            if self.memory.height(p) > 1073741823 || self.memory.depth(p) > 1073741823
                || self.memory.height(p) + self.memory.depth(p)
                    + self.equivalents.v_offset() > 1073741823
                || self.memory.width(p) + self.equivalents.h_offset() > 1073741823
            {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(984, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(985);
                self.errors.help_line[0] = StrNumber(986);
                self.error()?;
                if self.equivalents.tracing_output() <= 0 {
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.printer
                        .print_nl(
                            StrNumber(987),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.show_box(p)?;
                    self.equivalents
                        .end_diagnostic(true, &mut self.printer, &mut self.strings);
                }
                break 'l30;
            }
            if self.memory.height(p) + self.memory.depth(p) + self.equivalents.v_offset()
                > self.dvi.max_v
            {
                self.dvi.max_v = self.memory.height(p) + self.memory.depth(p)
                    + self.equivalents.v_offset();
            }
            if self.memory.width(p) + self.equivalents.h_offset() > self.dvi.max_h {
                self.dvi.max_h = self.memory.width(p) + self.equivalents.h_offset();
            }
            self.fix_pdfoutput()?;
            self.memory.temp_ptr = p;
            self.prepare_mag()?;
            pdf_last_resources = self.pdf_new_objnum()?;
            self.pdf_output.pdf_page_group_val = 0;
            self.pdf_fonts.pdf_font_list = Pointer(0);
            self.extensions.pdf_obj_list = Pointer(0);
            self.extensions.pdf_xform_list = Pointer(0);
            self.extensions.pdf_ximage_list = Pointer(0);
            self.pdf_objects.pdf_text_procset = false;
            self.pdf_objects.pdf_image_procset = 0;
            if !shipping_page {
                self.extensions.pdf_xform_width = self.memory.width(p);
                self.extensions.pdf_xform_height = self.memory.height(p);
                self.extensions.pdf_xform_depth = self.memory.depth(p);
                self.pdf_begin_dict(self.extensions.pdf_cur_form, 0)?;
                self.pdf_objects.pdf_last_stream = self.extensions.pdf_cur_form;
                self.dvi.cur_v = self.memory.height(p);
                self.dvi.cur_h = Scaled(0);
                self.pdf_page.pdf_origin_h = Scaled(0);
                self.pdf_page.pdf_origin_v = self.extensions.pdf_xform_height
                    + self.extensions.pdf_xform_depth;
            } else {
                self.extensions.cur_h_offset = self.equivalents.pdf_h_origin()
                    + self.equivalents.h_offset();
                self.extensions.cur_v_offset = self.equivalents.pdf_v_origin()
                    + self.equivalents.v_offset();
                if self.equivalents.pdf_page_width() != 0 {
                    self.extensions.cur_page_width = self.equivalents.pdf_page_width();
                } else {
                    self.extensions.cur_page_width = self.memory.width(p)
                        + 2 * self.extensions.cur_h_offset;
                };
                if self.equivalents.pdf_page_height() != 0 {
                    self.extensions.cur_page_height = self.equivalents.pdf_page_height();
                } else {
                    self.extensions.cur_page_height = self.memory.height(p)
                        + self.memory.depth(p) + 2 * self.extensions.cur_v_offset;
                };
                self.pdf_objects.pdf_last_page = self
                    .get_obj(1, self.dvi.total_pages + 1, (0 != 0))?;
                self.pdf_objects.set_obj_aux(self.pdf_objects.pdf_last_page, 1);
                self.pdf_new_dict(0, 0, 0)?;
                self.pdf_objects.pdf_last_stream = self.pdf_objects.obj_ptr;
                self.dvi.cur_h = self.extensions.cur_h_offset;
                self.dvi.cur_v = self.memory.height(p) + self.extensions.cur_v_offset;
                self.pdf_page.pdf_origin_h = Scaled(0);
                self.pdf_page.pdf_origin_v = self.extensions.cur_page_height;
                self.extensions.pdf_annot_list = Pointer(0);
                self.extensions.pdf_link_list = Pointer(0);
                self.extensions.pdf_dest_list = Pointer(0);
                self.extensions.pdf_bead_list = Pointer(0);
                self.extensions.last_thread = Pointer(0);
            };
            if !shipping_page {
                self.pdf_print(StrNumber(1127))?;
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
                self.pdf_print(StrNumber(1128))?;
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
                if self
                    .pdf_objects
                    .obj_xform_attr(self.extensions.pdf_cur_form, &self.pdf_memory) != 0
                {
                    self.pdf_print_toks_ln(
                        self
                            .pdf_objects
                            .obj_xform_attr(
                                self.extensions.pdf_cur_form,
                                &self.pdf_memory,
                            ),
                    )?;
                    self.memory
                        .delete_token_ref(
                            self
                                .pdf_objects
                                .obj_xform_attr(
                                    self.extensions.pdf_cur_form,
                                    &self.pdf_memory,
                                ),
                        );
                    self.pdf_objects
                        .set_obj_xform_attr(
                            self.extensions.pdf_cur_form,
                            Pointer(0),
                            &mut self.pdf_memory,
                        );
                }
                self.pdf_print(StrNumber(1129))?;
                self.pdf_print(StrNumber(1042))?;
                self.pdf_print_bp(self.extensions.pdf_xform_width)?;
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
                })[self.pdf_output.pdf_ptr as usize] = 32;
                self.pdf_output.pdf_ptr += 1;
                self.pdf_print_bp(
                    self.extensions.pdf_xform_height + self.extensions.pdf_xform_depth,
                )?;
                self.pdf_print(StrNumber(93))?;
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
                self.pdf_print(StrNumber(1130))?;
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
                self.pdf_print(StrNumber(1131))?;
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
                self.pdf_indirect_ln(StrNumber(1132), pdf_last_resources)?;
            }
            self.pdf_begin_stream()?;
            if shipping_page {
                self.prepare_mag()?;
                if self.equivalents.mag() != 1000 {
                    self.pdf_print_real(self.equivalents.mag(), 3)?;
                    self.pdf_print(StrNumber(1133))?;
                    self.pdf_print_real(self.equivalents.mag(), 3)?;
                    self.pdf_print(StrNumber(1134))?;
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
                }
            }
            self.pdfshipoutbegin(shipping_page);
            if shipping_page {
                self.pdf_out_colorstack_startpage()?;
            }
            if self.memory.type_(p) == VLIST_NODE {
                self.pdf_vlist_out()?;
            } else {
                self.pdf_hlist_out()?;
            };
            if shipping_page {
                self.dvi.total_pages += 1;
            }
            self.dvi.cur_s = -1;
            self.pdf_end_text()?;
            self.pdfshipoutend(shipping_page);
            self.pdf_end_stream()?;
            if shipping_page {
                self.pdf_begin_dict(self.pdf_objects.pdf_last_page, 1)?;
                self.pdf_print(StrNumber(1146))?;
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
                self.pdf_indirect_ln(StrNumber(1147), self.pdf_objects.pdf_last_stream)?;
                self.pdf_indirect_ln(StrNumber(1132), pdf_last_resources)?;
                mediabox_given = false;
                if self.equivalents.pdf_page_attr() != 0 {
                    s = PoolPointer(
                        self.tokens_to_string(self.equivalents.pdf_page_attr())?.0,
                    );
                    mediabox_given = self
                        .strings
                        .substr_of_str(StrNumber(1148), StrNumber(s.0));
                    self.strings.flush_str(StrNumber(s.0));
                }
                if !mediabox_given {
                    self.pdf_print(StrNumber(1149))?;
                    self.pdf_print_mag_bp(self.extensions.cur_page_width)?;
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
                    })[self.pdf_output.pdf_ptr as usize] = 32;
                    self.pdf_output.pdf_ptr += 1;
                    self.pdf_print_mag_bp(self.extensions.cur_page_height)?;
                    self.pdf_print(StrNumber(93))?;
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
                }
                if self.equivalents.pdf_page_attr() != 0 {
                    self.pdf_print_toks_ln(self.equivalents.pdf_page_attr())?;
                }
                if self.dvi.total_pages % 6 == 1 {
                    self.pdf_create_obj(2, 6)?;
                    self.pdf_objects.pdf_last_pages = self.pdf_objects.obj_ptr;
                }
                self.pdf_indirect_ln(StrNumber(1151), self.pdf_objects.pdf_last_pages)?;
                if self.pdf_output.pdf_page_group_val > 0 {
                    self.pdf_print(StrNumber(1150))?;
                    self.pdf_print_int(self.pdf_output.pdf_page_group_val)?;
                    self.pdf_print(StrNumber(1063))?;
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
                }
                if self.extensions.pdf_annot_list != 0
                    || self.extensions.pdf_link_list != 0
                {
                    self.pdf_print(StrNumber(1152))?;
                    k = self.extensions.pdf_annot_list.0;
                    while k != 0 {
                        self.pdf_print_int(self.memory.info(Pointer(k)))?;
                        self.pdf_print(StrNumber(1136))?;
                        k = self.memory.link(Pointer(k)).0;
                    }
                    k = self.extensions.pdf_link_list.0;
                    while k != 0 {
                        self.pdf_print_int(self.memory.info(Pointer(k)))?;
                        self.pdf_print(StrNumber(1136))?;
                        k = self.memory.link(Pointer(k)).0;
                    }
                    self.pdf_print(StrNumber(93))?;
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
                }
                if self.extensions.pdf_bead_list != 0 {
                    k = self.extensions.pdf_bead_list.0;
                    self.pdf_print(StrNumber(1153))?;
                    while k != 0 {
                        self.pdf_print_int(self.memory.info(Pointer(k)))?;
                        self.pdf_print(StrNumber(1136))?;
                        k = self.memory.link(Pointer(k)).0;
                    }
                    self.pdf_print(StrNumber(93))?;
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
                }
                self.pdf_end_dict()?;
            }
            if self.extensions.pdf_obj_list != 0 {
                k = self.extensions.pdf_obj_list.0;
                while k != 0 {
                    if !self.pdf_objects.is_obj_written(self.memory.info(Pointer(k))) {
                        self.pdf_write_obj(self.memory.info(Pointer(k)))?;
                    }
                    k = self.memory.link(Pointer(k)).0;
                }
            }
            if self.extensions.pdf_ximage_list != 0 {
                k = self.extensions.pdf_ximage_list.0;
                while k != 0 {
                    if !self.pdf_objects.is_obj_written(self.memory.info(Pointer(k))) {
                        self.pdf_write_image(self.memory.info(Pointer(k)))?;
                    }
                    k = self.memory.link(Pointer(k)).0;
                }
            }
            if self.extensions.pdf_xform_list != 0 {
                k = self.extensions.pdf_xform_list.0;
                while k != 0 {
                    if !self.pdf_objects.is_obj_written(self.memory.info(Pointer(k))) {
                        self.pdf_ship.saved_pdf_cur_form = self.extensions.pdf_cur_form;
                        self.extensions.pdf_cur_form = self.memory.info(Pointer(k));
                        save_font_list = self.pdf_fonts.pdf_font_list;
                        save_obj_list = self.extensions.pdf_obj_list;
                        save_xform_list = self.extensions.pdf_xform_list;
                        save_ximage_list = self.extensions.pdf_ximage_list;
                        save_text_procset = (self.pdf_objects.pdf_text_procset) as i32;
                        save_image_procset = self.pdf_objects.pdf_image_procset;
                        self.pdf_fonts.pdf_font_list = Pointer(0);
                        self.extensions.pdf_obj_list = Pointer(0);
                        self.extensions.pdf_xform_list = Pointer(0);
                        self.extensions.pdf_ximage_list = Pointer(0);
                        self.pdf_objects.pdf_text_procset = false;
                        self.pdf_objects.pdf_image_procset = 0;
                        self.pdf_ship_out(
                            self
                                .pdf_objects
                                .obj_xform_box(
                                    self.extensions.pdf_cur_form,
                                    &self.pdf_memory,
                                ),
                            false,
                        )?;
                        self.extensions.pdf_cur_form = self.pdf_ship.saved_pdf_cur_form;
                        self.pdf_fonts.pdf_font_list = save_font_list;
                        self.extensions.pdf_obj_list = save_obj_list;
                        self.extensions.pdf_xform_list = save_xform_list;
                        self.extensions.pdf_ximage_list = save_ximage_list;
                        self.pdf_objects.pdf_text_procset = (save_text_procset != 0);
                        self.pdf_objects.pdf_image_procset = save_image_procset;
                    }
                    k = self.memory.link(Pointer(k)).0;
                }
            }
            if shipping_page {
                self.pdf_page.pdf_origin_h = Scaled(0);
                self.pdf_page.pdf_origin_v = self.extensions.cur_page_height;
                if self.extensions.pdf_annot_list != 0 {
                    k = self.extensions.pdf_annot_list.0;
                    while k != 0 {
                        i = self.pdf_objects.obj_aux(self.memory.info(Pointer(k)));
                        self.pdf_begin_dict(self.memory.info(Pointer(k)), 1)?;
                        self.pdf_print(StrNumber(1159))?;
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
                        self.pdf_print_toks_ln(
                            Pointer(self.memory.pdf_annot_data(Pointer(i))),
                        )?;
                        self.pdf_rectangle(
                            self.memory.pdf_left(Pointer(i)),
                            self.memory.pdf_top(Pointer(i)),
                            self.memory.pdf_right(Pointer(i)),
                            self.memory.pdf_bottom(Pointer(i)),
                        )?;
                        self.pdf_end_dict()?;
                        k = self.memory.link(Pointer(k)).0;
                    }
                }
                if self.extensions.pdf_link_list != 0 {
                    k = self.extensions.pdf_link_list.0;
                    while k != 0 {
                        i = self.pdf_objects.obj_aux(self.memory.info(Pointer(k)));
                        self.pdf_begin_dict(self.memory.info(Pointer(k)), 1)?;
                        self.pdf_print(StrNumber(1159))?;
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
                        if self.memory.type_(self.memory.pdf_link_action(Pointer(i)))
                            != 3
                        {
                            self.pdf_print(StrNumber(1160))?;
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
                        if self.memory.pdf_link_attr(Pointer(i)) != 0 {
                            self.pdf_print_toks_ln(
                                Pointer(self.memory.pdf_link_attr(Pointer(i))),
                            )?;
                        }
                        self.pdf_rectangle(
                            self.memory.pdf_left(Pointer(i)),
                            self.memory.pdf_top(Pointer(i)),
                            self.memory.pdf_right(Pointer(i)),
                            self.memory.pdf_bottom(Pointer(i)),
                        )?;
                        if self.memory.type_(self.memory.pdf_link_action(Pointer(i)))
                            != 3
                        {
                            self.pdf_print(StrNumber(1161))?;
                        }
                        self.write_action(self.memory.pdf_link_action(Pointer(i)))?;
                        self.pdf_end_dict()?;
                        k = self.memory.link(Pointer(k)).0;
                    }
                    k = self.extensions.pdf_link_list.0;
                    while k != 0 {
                        i = self.pdf_objects.obj_aux(self.memory.info(Pointer(k)));
                        if self.memory.info(Pointer(i)) == 268435455 {
                            self.memory.flush_whatsit_node(Pointer(i), 16)?;
                        }
                        k = self.memory.link(Pointer(k)).0;
                    }
                }
                if self.extensions.pdf_dest_list != 0 {
                    k = self.extensions.pdf_dest_list.0;
                    while k != 0 {
                        if self.pdf_objects.is_obj_written(self.memory.info(Pointer(k)))
                        {
                            return Err(Exit::PdfError(StrNumber(1155), StrNumber(1162)));
                        } else {
                            i = self.pdf_objects.obj_aux(self.memory.info(Pointer(k)));
                            if self.memory.pdf_dest_named_id(Pointer(i)) > 0
                                && self.memory.pdf_dest_objnum(i) == 0
                            {
                                self.pdf_begin_dict(self.memory.info(Pointer(k)), 1)?;
                                self.pdf_print(StrNumber(1163))?;
                            } else {
                                self.pdf_begin_obj(self.memory.info(Pointer(k)), 1)?;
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
                            })[self.pdf_output.pdf_ptr as usize] = 91;
                            self.pdf_output.pdf_ptr += 1;
                            if self.memory.pdf_dest_objnum(i) == 0 {
                                self.pdf_print_int(self.pdf_objects.pdf_last_page)?;
                            } else {
                                self.pdf_print_int(self.memory.pdf_dest_objnum(i))?;
                            };
                            self.pdf_print(StrNumber(1136))?;
                            match self.memory.pdf_dest_type(Pointer(i)) {
                                Type(0) => {
                                    self.pdf_print(StrNumber(1164))?;
                                    self.pdf_print_mag_bp(
                                        self.pdf_page.pdf_x(self.memory.pdf_left(Pointer(i))),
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
                                    self.pdf_print_mag_bp(
                                        self.pdf_page.pdf_origin_v - self.memory.pdf_top(Pointer(i)),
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
                                    if self.memory.pdf_dest_xyz_zoom(i) == 0 {
                                        self.pdf_print(StrNumber(1165))?;
                                    } else {
                                        self.pdf_print_int(
                                            self.memory.pdf_dest_xyz_zoom(i) / 1000,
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
                                        })[self.pdf_output.pdf_ptr as usize] = 46;
                                        self.pdf_output.pdf_ptr += 1;
                                        self.pdf_print_int(
                                            self.memory.pdf_dest_xyz_zoom(i) % 1000,
                                        )?;
                                    };
                                }
                                Type(1) => {
                                    self.pdf_print(StrNumber(1166))?;
                                }
                                Type(2) => {
                                    self.pdf_print(StrNumber(1167))?;
                                    self.pdf_print_mag_bp(
                                        self.pdf_page.pdf_origin_v - self.memory.pdf_top(Pointer(i)),
                                    )?;
                                }
                                Type(3) => {
                                    self.pdf_print(StrNumber(1168))?;
                                    self.pdf_print_mag_bp(
                                        self.pdf_page.pdf_x(self.memory.pdf_left(Pointer(i))),
                                    )?;
                                }
                                Type(4) => {
                                    self.pdf_print(StrNumber(1169))?;
                                }
                                Type(5) => {
                                    self.pdf_print(StrNumber(1170))?;
                                    self.pdf_print_mag_bp(
                                        self.pdf_page.pdf_origin_v - self.memory.pdf_top(Pointer(i)),
                                    )?;
                                }
                                Type(6) => {
                                    self.pdf_print(StrNumber(1171))?;
                                    self.pdf_print_mag_bp(
                                        self.pdf_page.pdf_x(self.memory.pdf_left(Pointer(i))),
                                    )?;
                                }
                                Type(7) => {
                                    self.pdf_print(StrNumber(1172))?;
                                    self.pdf_print_rect_spec(Pointer(i))?;
                                }
                                _ => {
                                    return Err(
                                        Exit::PdfError(StrNumber(1155), StrNumber(1173)),
                                    );
                                }
                            };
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
                            if self.memory.pdf_dest_named_id(Pointer(i)) > 0
                                && self.memory.pdf_dest_objnum(i) == 0
                            {
                                self.pdf_end_dict()?;
                            } else {
                                self.pdf_end_obj()?;
                            };
                        };
                        k = self.memory.link(Pointer(k)).0;
                    }
                }
                if self.extensions.pdf_bead_list != 0 {
                    k = self.extensions.pdf_bead_list.0;
                    while k != 0 {
                        self.pdf_new_obj(0, 0, 1)?;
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
                        })[self.pdf_output.pdf_ptr as usize] = 91;
                        self.pdf_output.pdf_ptr += 1;
                        i = self
                            .pdf_objects
                            .obj_bead_rect(
                                self.memory.info(Pointer(k)),
                                &self.pdf_memory,
                            );
                        self.pdf_print_rect_spec(Pointer(i))?;
                        if self.memory.info(Pointer(i)) == 268435455 {
                            self.memory.flush_whatsit_node(Pointer(i), 21)?;
                        }
                        self.pdf_print(StrNumber(93))?;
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
                        self.pdf_objects
                            .set_obj_bead_rect(
                                self.memory.info(Pointer(k)),
                                self.pdf_objects.obj_ptr,
                                &mut self.pdf_memory,
                            );
                        self.pdf_end_obj()?;
                        k = self.memory.link(Pointer(k)).0;
                    }
                }
            }
            self.pdf_begin_dict(pdf_last_resources, 1)?;
            if shipping_page {
                if self.equivalents.pdf_page_resources() != 0 {
                    self.pdf_print_toks_ln(
                        Pointer(self.equivalents.pdf_page_resources()),
                    )?;
                }
            } else if self
                .pdf_objects
                .obj_xform_resources(self.extensions.pdf_cur_form, &self.pdf_memory) != 0
            {
                self.pdf_print_toks_ln(
                    self
                        .pdf_objects
                        .obj_xform_resources(
                            self.extensions.pdf_cur_form,
                            &self.pdf_memory,
                        ),
                )?;
                self.memory
                    .delete_token_ref(
                        self
                            .pdf_objects
                            .obj_xform_resources(
                                self.extensions.pdf_cur_form,
                                &self.pdf_memory,
                            ),
                    );
                self.pdf_objects
                    .set_obj_xform_resources(
                        self.extensions.pdf_cur_form,
                        Pointer(0),
                        &mut self.pdf_memory,
                    );
            }
            if self.pdf_fonts.pdf_font_list != 0 {
                self.pdf_print(StrNumber(1135))?;
                k = self.pdf_fonts.pdf_font_list.0;
                while k != 0 {
                    self.pdf_print(StrNumber(1031))?;
                    if self.pdf_fonts.pdf_font_num[self.memory.info(Pointer(k)) as usize]
                        < 0
                    {
                        self.pdf_objects.ff = -self
                            .pdf_fonts
                            .pdf_font_num[self.memory.info(Pointer(k)) as usize];
                    } else {
                        self.pdf_objects.ff = self.memory.info(Pointer(k));
                    };
                    self.pdf_print_int(self.pdf_objects.ff)?;
                    if self.pdf_fonts.pdf_resname_prefix != 0 {
                        self.pdf_print(self.pdf_fonts.pdf_resname_prefix)?;
                    }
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
                    })[self.pdf_output.pdf_ptr as usize] = 32;
                    self.pdf_output.pdf_ptr += 1;
                    self.pdf_print_int(
                        self.pdf_fonts.pdf_font_num[self.pdf_objects.ff as usize],
                    )?;
                    self.pdf_print(StrNumber(1136))?;
                    k = self.memory.link(Pointer(k)).0;
                }
                self.pdf_print(StrNumber(1011))?;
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
                self.pdf_objects.pdf_text_procset = true;
            }
            if self.extensions.pdf_xform_list != 0
                || self.extensions.pdf_ximage_list != 0
            {
                self.pdf_print(StrNumber(1137))?;
                k = self.extensions.pdf_xform_list.0;
                while k != 0 {
                    self.pdf_print(StrNumber(1138))?;
                    self.pdf_print_int(
                        self.pdf_objects.obj_info(self.memory.info(Pointer(k))),
                    )?;
                    if self.pdf_fonts.pdf_resname_prefix != 0 {
                        self.pdf_print(self.pdf_fonts.pdf_resname_prefix)?;
                    }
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
                    })[self.pdf_output.pdf_ptr as usize] = 32;
                    self.pdf_output.pdf_ptr += 1;
                    self.pdf_print_int(self.memory.info(Pointer(k)))?;
                    self.pdf_print(StrNumber(1136))?;
                    k = self.memory.link(Pointer(k)).0;
                }
                k = self.extensions.pdf_ximage_list.0;
                while k != 0 {
                    self.pdf_print(StrNumber(1139))?;
                    self.pdf_print_int(
                        self.pdf_objects.obj_info(self.memory.info(Pointer(k))),
                    )?;
                    if self.pdf_fonts.pdf_resname_prefix != 0 {
                        self.pdf_print(self.pdf_fonts.pdf_resname_prefix)?;
                    }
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
                    })[self.pdf_output.pdf_ptr as usize] = 32;
                    self.pdf_output.pdf_ptr += 1;
                    self.pdf_print_int(self.memory.info(Pointer(k)))?;
                    self.pdf_print(StrNumber(1136))?;
                    self.update_image_procset(
                        self
                            .pdf_objects
                            .obj_ximage_data(
                                self.memory.info(Pointer(k)),
                                &self.pdf_memory,
                            ),
                    );
                    k = self.memory.link(Pointer(k)).0;
                }
                self.pdf_print(StrNumber(1011))?;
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
            }
            if self.equivalents.pdf_omit_procset() < 0
                || self.equivalents.pdf_omit_procset() == 0
                    && self.equivalents.pdf_major_version() < 2
            {
                self.pdf_print(StrNumber(1140))?;
                if self.pdf_objects.pdf_text_procset {
                    self.pdf_print(StrNumber(1141))?;
                }
                if self.check_image_b(self.pdf_objects.pdf_image_procset) {
                    self.pdf_print(StrNumber(1142))?;
                }
                if self.check_image_c(self.pdf_objects.pdf_image_procset) {
                    self.pdf_print(StrNumber(1143))?;
                }
                if self.check_image_i(self.pdf_objects.pdf_image_procset) {
                    self.pdf_print(StrNumber(1144))?;
                }
                self.pdf_print(StrNumber(1145))?;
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
            }
            self.pdf_end_dict()?;
            self.memory.flush_list(self.pdf_fonts.pdf_font_list);
            self.memory.flush_list(self.extensions.pdf_obj_list);
            self.memory.flush_list(self.extensions.pdf_xform_list);
            self.memory.flush_list(self.extensions.pdf_ximage_list);
            if shipping_page {
                self.memory.flush_list(self.extensions.pdf_annot_list);
                self.memory.flush_list(self.extensions.pdf_link_list);
                self.memory.flush_list(self.extensions.pdf_dest_list);
                self.memory.flush_list(self.extensions.pdf_bead_list);
            }
        };
        if self.etex.etex_ex() {
            if self.etex.lr_problems > 0 {
                self.printer.print_ln();
                self.printer
                    .print_nl(StrNumber(2006), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.etex.lr_problems / 10000,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(2007, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.etex.lr_problems % 10000,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(2008, &mut self.equivalents, &mut self.strings);
                self.etex.lr_problems = 0;
                self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
                self.printer.print_ln();
            }
            if self.etex.lr_ptr != 0 || self.etex.cur_dir != LEFT_TO_RIGHT {
                return Err(Exit::Confusion(StrNumber(2010)));
            }
        }
        if self.equivalents.tracing_output() <= 0 && shipping_page {
            self.printer.print_char(93, &mut self.equivalents, &mut self.strings);
        }
        self.dvi.dead_cycles = 0;
        self.printer.term_out.flush();
        if self.equivalents.tracing_stats() > 1 {
            self.printer
                .print_nl(StrNumber(981), &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.var_used,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(38, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.dyn_used,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(59, &mut self.equivalents, &mut self.strings);
        }
        self.memory.flush_node_list(p)?;
        if self.equivalents.tracing_stats() > 1 {
            self.printer.print(982, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.var_used,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(38, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.dyn_used,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(983, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.hi_mem_min - self.memory.lo_mem_max - 1,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_ln();
        }
        Ok(())
    }

    /// Output the box `p`.
    ///
    /// Now we are ready to declare our new procedure `ship_out`.  It will call
    /// [`pdf_ship_out`] if the integer parameter [`pdf_output`] is positive; otherwise it
    /// will call [`dvi_ship_out`], which is the TeX original `ship_out`.
    ///
    /// §798
    ///
    /// [`dvi_ship_out`]: crate::Tex::dvi_ship_out
    /// [`pdf_output`]: crate::equivalents::Equivalents::pdf_output
    /// [`pdf_ship_out`]: crate::Tex::pdf_ship_out
    pub fn ship_out(&mut self, mut p: Pointer) -> Result<(), Exit> {
        self.fix_pdfoutput()?;
        if self.equivalents.pdf_output() > 0 {
            self.pdf_ship_out(p, true)?;
        } else {
            self.dvi_ship_out(p)?;
        };
        Ok(())
    }

    /// Destinations that have been referenced but don’t exists have
    /// `obj_dest_ptr=null`. Leaving them undefined might cause troubles for
    /// PDF browsers, so we need to fix them.
    ///
    /// §802
    pub fn pdf_fix_dest(&mut self, mut k: i32) -> Result<(), Exit> {
        if self.pdf_objects.obj_aux(k) != 0 {
            return Ok(());
        }
        self.pdf_warning(StrNumber(1182), StrNumber(347), true, false);
        if self.pdf_objects.obj_info(k) < 0 {
            self.printer.print(1183, &mut self.equivalents, &mut self.strings);
            self.printer
                .print(
                    -self.pdf_objects.obj_info(k),
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(125, &mut self.equivalents, &mut self.strings);
        } else {
            self.printer.print(1184, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.pdf_objects.obj_info(k),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        };
        self.printer.print(1185, &mut self.equivalents, &mut self.strings);
        self.printer.print_ln();
        self.printer.print_ln();
        self.pdf_begin_obj(k, 1)?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        })[self.pdf_output.pdf_ptr as usize] = 91;
        self.pdf_output.pdf_ptr += 1;
        self.pdf_print_int(self.pdf_objects.head_tab[0])?;
        self.pdf_print(StrNumber(1186))?;
        if self.pdf_output.pdf_os_mode
            && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
        {
            self.pdf_output.pdf_os_get_os_buf(1)?;
        } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        self.pdf_end_obj()?;
        Ok(())
    }

    /// The same for structure destinations, except that there is no sensible default
    /// object to point to.
    ///
    /// §804
    pub fn pdf_fix_struct_dest(&mut self, mut k: i32) {
        if self.pdf_objects.obj_aux(k) != 0 {
            return;
        }
        self.pdf_warning(StrNumber(1187), StrNumber(347), false, false);
        if self.pdf_objects.obj_info(k) < 0 {
            self.printer.print(1183, &mut self.equivalents, &mut self.strings);
            self.printer
                .print(
                    -self.pdf_objects.obj_info(k),
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(125, &mut self.equivalents, &mut self.strings);
        } else {
            self.printer.print(1184, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.pdf_objects.obj_info(k),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        };
        self.printer.print(1188, &mut self.equivalents, &mut self.strings);
        self.printer.print_ln();
        self.printer.print_ln();
    }

    /// Print info object.
    ///
    /// If the same keys in a dictionary are given several times, then it is not
    /// defined which value is chosen by an application.  Therefore the keys
    /// `/Producer` and `/Creator` are only set if the token list
    /// [`pdf_info_toks`] converted to a string does not contain these key strings.
    ///
    /// §814
    ///
    /// [`pdf_info_toks`]: field@crate::extensions::Extensions::pdf_info_toks
    pub fn pdf_print_info(&mut self) -> Result<(), Exit> {
        let mut s: StrNumber = StrNumber(0);
        let mut creator_given: bool = false;
        let mut producer_given: bool = false;
        let mut creationdate_given: bool = false;
        let mut moddate_given: bool = false;
        let mut trapped_given: bool = false;
        self.pdf_new_dict(0, 0, 3)?;
        creator_given = false;
        producer_given = false;
        creationdate_given = false;
        moddate_given = false;
        trapped_given = false;
        if self.extensions.pdf_info_toks != 0 {
            s = self.tokens_to_string(self.extensions.pdf_info_toks)?;
            creator_given = self.strings.substr_of_str(StrNumber(1206), s);
            producer_given = self.strings.substr_of_str(StrNumber(1207), s);
            creationdate_given = self.strings.substr_of_str(StrNumber(1208), s);
            moddate_given = self.strings.substr_of_str(StrNumber(1209), s);
            trapped_given = self.strings.substr_of_str(StrNumber(1210), s);
        }
        if !producer_given {
            self.pdf_print(StrNumber(1216))?;
            self.pdf_print_int(140 / 100)?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
            })[self.pdf_output.pdf_ptr as usize] = 46;
            self.pdf_output.pdf_ptr += 1;
            self.pdf_print_int(140 % 100)?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
            })[self.pdf_output.pdf_ptr as usize] = 46;
            self.pdf_output.pdf_ptr += 1;
            self.pdf_print(StrNumber(257))?;
            self.pdf_print(StrNumber(41))?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        }
        if self.extensions.pdf_info_toks != 0 {
            if self.strings.length(s) > 0 {
                self.pdf_print(s)?;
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
            }
            self.strings.flush_str(s);
            self.memory.delete_token_ref(self.extensions.pdf_info_toks);
            self.extensions.pdf_info_toks = Pointer(0);
        }
        if !creator_given {
            self.pdf_str_entry_ln(StrNumber(1211), StrNumber(1212))?;
        }
        if self.equivalents.pdf_info_omit_date() == 0 {
            if !creationdate_given {
                self.print_creation_date();
            }
            if !moddate_given {
                self.print_mod_date();
            }
        }
        if !trapped_given {
            self.pdf_print(StrNumber(1213))?;
            if self.pdf_output.pdf_os_mode
                && 1 + self.pdf_output.pdf_ptr > self.pdf_output.pdf_buf_size
            {
                self.pdf_output.pdf_os_get_os_buf(1)?;
            } else if !self.pdf_output.pdf_os_mode && 1 > self.pdf_output.pdf_buf_size {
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
        }
        if self.equivalents.pdf_suppress_ptex_info() % 2 == 0 {
            if self.equivalents.get_ptex_use_underscore() {
                self.pdf_str_entry_ln(StrNumber(1214), self.pdf_ship.pdftex_banner)?;
            } else {
                self.pdf_str_entry_ln(StrNumber(1215), self.pdf_ship.pdftex_banner)?;
            };
        }
        self.pdf_end_dict()?;
        Ok(())
    }
}
