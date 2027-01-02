//! From `writefont`.

use crate::Tex;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::fonts::InternalFontNumber;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn comp_fo_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(self.external.c.memory.get(self.external.c.memory.get(pa.cast::<FoEntry>().fm()).tfm_name()), self.external.c.memory.get(self.external.c.memory.get(pb.cast::<FoEntry>().fm()).tfm_name()))
    }

    pub(crate) fn comp_fd_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        let mut i: i32 = 0;
        let p1: Ptr<FdEntry> = pa.cast::<FdEntry>();
        let p2: Ptr<FdEntry> = pb.cast::<FdEntry>();
        assert!(!self.external.c.memory.get(p1.fm()).is_null() && !self.external.c.memory.get(self.external.c.memory.get(p1.fm()).ff_name()).is_null() && !self.external.c.memory.get(p2.fm()).is_null() && !self.external.c.memory.get(self.external.c.memory.get(p2.fm()).ff_name()).is_null());
        i = self.external.c.memory.strcmp(self.external.c.memory.get(self.external.c.memory.get(p1.fm()).ff_name()), self.external.c.memory.get(self.external.c.memory.get(p2.fm()).ff_name()));
        if i != 0 {
            return i;
        }
        if self.external.c.memory.get(self.external.c.memory.get(p1.fm()).slant()) > self.external.c.memory.get(self.external.c.memory.get(p2.fm()).slant()) {
            return 1;
        }
        if self.external.c.memory.get(self.external.c.memory.get(p1.fm()).slant()) < self.external.c.memory.get(self.external.c.memory.get(p2.fm()).slant()) {
            return -1;
        }
        if self.external.c.memory.get(self.external.c.memory.get(p1.fm()).extend()) > self.external.c.memory.get(self.external.c.memory.get(p2.fm()).extend()) {
            return 1;
        }
        if self.external.c.memory.get(self.external.c.memory.get(p1.fm()).extend()) < self.external.c.memory.get(self.external.c.memory.get(p2.fm()).extend()) {
            return -1;
        }
        0
    }

    fn new_fo_entry(&mut self) -> Ptr<FoEntry> {
        let mut fo: Ptr<FoEntry> = Ptr::null();
        fo = self.external.c.memory.xmalloc(56).cast::<FoEntry>();
        self.external.c.memory.set(fo.fo_objnum(), 0);
        self.external.c.memory.set(fo.tex_font(), 0);
        self.external.c.memory.set(fo.fm(), Ptr::null());
        self.external.c.memory.set(fo.fd(), Ptr::null());
        self.external.c.memory.set(fo.fe(), Ptr::null());
        self.external.c.memory.set(fo.cw(), Ptr::null());
        self.external.c.memory.set(fo.first_char(), 1);
        self.external.c.memory.set(fo.last_char(), 0);
        self.external.c.memory.set(fo.tounicode_objnum(), 0);
        fo
    }

    pub(crate) fn new_fd_entry(&mut self) -> Ptr<FdEntry> {
        let mut fd: Ptr<FdEntry> = Ptr::null();
        let mut i: i32 = 0;
        fd = self.external.c.memory.xmalloc(176).cast::<FdEntry>();
        self.external.c.memory.set(fd.fd_objnum(), 0);
        self.external.c.memory.set(fd.fontname(), Ptr::null());
        self.external.c.memory.set(fd.subset_tag(), Ptr::null());
        self.external.c.memory.set(fd.ff_found(), 0);
        self.external.c.memory.set(fd.ff_objnum(), 0);
        self.external.c.memory.set(fd.fn_objnum(), 0);
        self.external.c.memory.set(fd.all_glyphs(), 0);
        self.external.c.memory.set(fd.write_ttf_glyph_names(), 0);
        i = 0;
        while i < 11 {
            self.external.c.memory.set(fd.font_dim().at(i).val(), 0);
            self.external.c.memory.set(fd.font_dim().at(i).set(), 0);
            i += 1;
        }
        self.external.c.memory.set(fd.fe(), Ptr::null());
        self.external.c.memory.set(fd.builtin_glyph_names(), Ptr::null());
        self.external.c.memory.set(fd.fm(), Ptr::null());
        self.external.c.memory.set(fd.tx_tree(), Ptr::null());
        self.external.c.memory.set(fd.gl_tree(), Ptr::null());
        fd
    }

    fn new_cw_entry(&mut self) -> Ptr<CwEntry> {
        let mut cw: Ptr<CwEntry> = Ptr::null();
        cw = self.external.c.memory.xmalloc(16).cast::<CwEntry>();
        self.external.c.memory.set(cw.cw_objnum(), 0);
        self.external.c.memory.set(cw.width(), Ptr::null());
        cw
    }

    fn preset_fontmetrics(&mut self, fd: Ptr<FdEntry>, f: i32) {
        let mut i: i32 = 0;
        let value = self.fonts.get_slant(InternalFontNumber(f)).0 as f64 / 65536.0;
        let value_2 = across(self.pdf_output.divide_scaled(Scaled((-value.atan() * (180.0 / 3.1415926535897931)) as i32), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 3)).0;
        self.external.c.memory.set(fd.font_dim().at(3).val(), value_2);
        let value_3 = self.fonts.get_charheight(InternalFontNumber(f), b'h' as i32).0;
        let value_4 = across(self.pdf_output.divide_scaled(Scaled(value_3), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 3)).0;
        self.external.c.memory.set(fd.font_dim().val(), value_4);
        let value_5 = self.fonts.get_charheight(InternalFontNumber(f), b'H' as i32).0;
        let value_6 = across(self.pdf_output.divide_scaled(Scaled(value_5), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 3)).0;
        self.external.c.memory.set(fd.font_dim().at(1).val(), value_6);
        let value_7 = self.fonts.get_chardepth(InternalFontNumber(f), b'y' as i32).0;
        i = -across(self.pdf_output.divide_scaled(Scaled(value_7), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 3)).0;
        self.external.c.memory.set(fd.font_dim().at(2).val(), if i < 0 { i } else { 0 });
        let value_8 = self.fonts.get_charwidth(InternalFontNumber(f), b'.' as i32).0 / 3;
        let value_9 = across(self.pdf_output.divide_scaled(Scaled(value_8), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 3)).0;
        self.external.c.memory.set(fd.font_dim().at(4).val(), value_9);
        let value_10 = self.fonts.get_x_height(InternalFontNumber(f)).0;
        let value_11 = across(self.pdf_output.divide_scaled(Scaled(value_10), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 3)).0;
        self.external.c.memory.set(fd.font_dim().at(5).val(), value_11);
        self.external.c.memory.set(fd.font_dim().at(6).val(), 0);
        self.external.c.memory.set(fd.font_dim().at(7).val(), self.external.c.memory.get(fd.font_dim().at(2).val()));
        let value_12 = self.fonts.get_quad(InternalFontNumber(f)).0;
        let value_13 = across(self.pdf_output.divide_scaled(Scaled(value_12), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 3)).0;
        self.external.c.memory.set(fd.font_dim().at(8).val(), value_13);
        self.external.c.memory.set(fd.font_dim().at(9).val(), if self.external.c.memory.get(fd.font_dim().at(1).val()) > self.external.c.memory.get(fd.font_dim().val()) { self.external.c.memory.get(fd.font_dim().at(1).val()) } else { self.external.c.memory.get(fd.font_dim().val()) });
        i = 0;
        while i < 10 {
            self.external.c.memory.set(fd.font_dim().at(i).set(), 1);
            i += 1;
        }
    }

    fn fix_fontmetrics(&mut self, fd: Ptr<FdEntry>) {
        let p: Ptr<Intparm> = fd.font_dim();
        if self.external.c.memory.get(p.at(6).set()) == 0 || self.external.c.memory.get(p.at(7).set()) == 0 || self.external.c.memory.get(p.at(8).set()) == 0 || self.external.c.memory.get(p.at(9).set()) == 0 {
            self.pdftex_warn(c!(b"font `%s' doesn't have a BoundingBox"), &[self.external.c.memory.get(self.external.c.memory.get(fd.fm()).ff_name()).into()]);
            return;
        }
        if self.external.c.memory.get(p.set()) == 0 {
            self.external.c.memory.set(p.val(), self.external.c.memory.get(p.at(9).val()));
            self.external.c.memory.set(p.set(), 1);
        }
        if self.external.c.memory.get(p.at(2).set()) == 0 {
            self.external.c.memory.set(p.at(2).val(), self.external.c.memory.get(p.at(7).val()));
            self.external.c.memory.set(p.at(2).set(), 1);
        }
        if self.external.c.memory.get(p.at(1).set()) == 0 {
            self.external.c.memory.set(p.at(1).val(), self.external.c.memory.get(p.at(9).val()));
            self.external.c.memory.set(p.at(1).set(), 1);
        }
    }

    fn write_fontmetrics(&mut self, fd: Ptr<FdEntry>) {
        let mut i: i32 = 0;
        self.fix_fontmetrics(fd);
        if self.external.c.memory.get(fd.font_dim().at(6).set()) != 0 && self.external.c.memory.get(fd.font_dim().at(7).set()) != 0 && self.external.c.memory.get(fd.font_dim().at(8).set()) != 0 && self.external.c.memory.get(fd.font_dim().at(9).set()) != 0 {
            self.pdf_printf(c!(b"/%s [%i %i %i %i]\n"), &[self.external.c.memory.get(self.external.c.writefont_font_key.at(6).pdfname()).into(), self.external.c.memory.get(fd.font_dim().at(6).val()).into(), self.external.c.memory.get(fd.font_dim().at(7).val()).into(), self.external.c.memory.get(fd.font_dim().at(8).val()).into(), self.external.c.memory.get(fd.font_dim().at(9).val()).into()]);
        }
        i = 0;
        while i < 6 {
            if self.external.c.memory.get(fd.font_dim().at(i).set()) != 0 {
                self.pdf_printf(c!(b"/%s %i\n"), &[self.external.c.memory.get(self.external.c.writefont_font_key.at(i).pdfname()).into(), self.external.c.memory.get(fd.font_dim().at(i).val()).into()]);
            }
            i += 1;
        }
    }

    fn preset_fontname(&mut self, fo: Ptr<FoEntry>) {
        if !self.external.c.memory.get(self.external.c.memory.get(fo.fm()).ps_name()).is_null() {
            let value = self.external.c.memory.xstrdup(self.external.c.memory.get(self.external.c.memory.get(fo.fm()).ps_name()));
            self.external.c.memory.set(self.external.c.memory.get(fo.fd()).fontname(), value);
        } else {
            let value_2 = self.external.c.memory.xstrdup(self.external.c.memory.get(self.external.c.memory.get(fo.fm()).tfm_name()));
            self.external.c.memory.set(self.external.c.memory.get(fo.fd()).fontname(), value_2);
        }
    }

    fn write_fontname(&mut self, fd: Ptr<FdEntry>, key: Ptr<i8>) {
        assert!(!self.external.c.memory.get(fd.fontname()).is_null());
        self.pdf_puts(c!(b"/"));
        if !key.is_null() {
            self.pdf_printf(c!(b"%s /"), &[key.into()]);
        }
        if !self.external.c.memory.get(fd.subset_tag()).is_null() {
            self.pdf_printf(c!(b"%s+"), &[self.external.c.memory.get(fd.subset_tag()).into()]);
        }
        self.pdf_printf(c!(b"%s\n"), &[self.external.c.memory.get(fd.fontname()).into()]);
    }

    fn write_fontname_object(&mut self, fd: Ptr<FdEntry>) {
        assert!(self.external.c.memory.get(fd.fn_objnum()) != 0);
        across(self.pdf_begin_obj(self.external.c.memory.get(fd.fn_objnum()), 1));
        self.write_fontname(fd, Ptr::null());
        across(self.pdf_end_obj());
    }

    pub(crate) fn lookup_fd_entry(&mut self, s: Ptr<i8>, slant: i32, extend: i32) -> Ptr<FdEntry> {
        let frame = self.external.c.memory.enter();
        let fd = self.external.c.memory.local::<FdEntry>(1);
        let fm = self.external.c.memory.local::<FmEntry>(1);
        assert!(!s.is_null());
        self.external.c.memory.set(fm.ff_name(), s);
        self.external.c.memory.set(fm.slant(), slant);
        self.external.c.memory.set(fm.extend(), extend);
        self.external.c.memory.set(fd.fm(), fm);
        if self.external.c.fd_tree.is_null() {
            self.external.c.fd_tree = self.avl_create(COMP_FD_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.fd_tree.is_null());
        }
        let result = self.avl_find(self.external.c.fd_tree, fd.cast::<Void>()).cast::<FdEntry>();
        self.external.c.memory.leave(frame);
        result
    }

    fn lookup_fontdescriptor(&mut self, fo: Ptr<FoEntry>) -> Ptr<FdEntry> {
        assert!(!fo.is_null());
        assert!(!self.external.c.memory.get(fo.fm()).is_null());
        assert!(!self.external.c.memory.get(self.external.c.memory.get(fo.fm()).ff_name()).is_null());
        self.lookup_fd_entry(self.external.c.memory.get(self.external.c.memory.get(fo.fm()).ff_name()), self.external.c.memory.get(self.external.c.memory.get(fo.fm()).slant()), self.external.c.memory.get(self.external.c.memory.get(fo.fm()).extend()))
    }

    pub(crate) fn register_fd_entry(&mut self, fd: Ptr<FdEntry>) {
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        if self.external.c.fd_tree.is_null() {
            self.external.c.fd_tree = self.avl_create(COMP_FD_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.fd_tree.is_null());
        }
        assert!(!fd.is_null() && !self.external.c.memory.get(fd.fm()).is_null() && !self.external.c.memory.get(self.external.c.memory.get(fd.fm()).ff_name()).is_null());
        assert!(self.lookup_fd_entry(self.external.c.memory.get(self.external.c.memory.get(fd.fm()).ff_name()), self.external.c.memory.get(self.external.c.memory.get(fd.fm()).slant()), self.external.c.memory.get(self.external.c.memory.get(fd.fm()).extend())).is_null());
        aa = self.avl_probe(self.external.c.fd_tree, fd.cast::<Void>());
        assert!(!aa.is_null());
    }

    fn create_fontdescriptor(&mut self, fo: Ptr<FoEntry>, f: i32) {
        assert!(!fo.is_null());
        assert!(!self.external.c.memory.get(fo.fm()).is_null());
        assert!(self.external.c.memory.get(fo.fd()).is_null());
        let value = self.new_fd_entry();
        self.external.c.memory.set(fo.fd(), value);
        self.preset_fontname(fo);
        self.preset_fontmetrics(self.external.c.memory.get(fo.fd()), f);
        self.external.c.memory.set(self.external.c.memory.get(fo.fd()).fe(), self.external.c.memory.get(fo.fe()));
        self.external.c.memory.set(self.external.c.memory.get(fo.fd()).fm(), self.external.c.memory.get(fo.fm()));
        let value_2 = self.avl_create(COMP_STRING_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
        self.external.c.memory.set(self.external.c.memory.get(fo.fd()).gl_tree(), value_2);
        assert!(!self.external.c.memory.get(self.external.c.memory.get(fo.fd()).gl_tree()).is_null());
    }

    fn mark_reenc_glyphs(&mut self, fo: Ptr<FoEntry>, f: i32) {
        let mut i: i32 = 0;
        let mut g: Ptr<Ptr<i8>> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        assert!(!self.external.c.memory.get(fo.fe()).is_null());
        if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 2 != 0 {
            assert!(self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 1 != 0);
            g = self.external.c.memory.get(self.external.c.memory.get(fo.fe()).glyph_names());
            i = self.external.c.memory.get(fo.first_char());
            while i <= self.external.c.memory.get(fo.last_char()) {
                if self.pdf_fonts.pdf_char_used[f as usize][(i / 8) as usize] as i32 & 1_i32 << i % 8 != 0 && self.external.c.memory.get(g.at(i)) != self.external.c.notdef && self.avl_find(self.external.c.memory.get(self.external.c.memory.get(fo.fd()).gl_tree()), self.external.c.memory.get(g.at(i)).cast::<Void>()).cast::<i8>().is_null() {
                    let value = self.external.c.memory.xstrdup(self.external.c.memory.get(g.at(i))).cast::<Void>();
                    aa = self.avl_probe(self.external.c.memory.get(self.external.c.memory.get(fo.fd()).gl_tree()), value);
                    assert!(!aa.is_null());
                }
                i += 1;
            }
        }
    }

    fn mark_chars(&mut self, fo: Ptr<FoEntry>, mut tx_tree: Ptr<AvlTable>, f: i32) -> Ptr<AvlTable> {
        let frame = self.external.c.memory.enter();
        let i = self.external.c.memory.local::<i32>(1);
        let mut j: Ptr<i32> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        if tx_tree.is_null() {
            tx_tree = self.avl_create(COMP_INT_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!tx_tree.is_null());
        }
        self.external.c.memory.set(i, self.external.c.memory.get(fo.first_char()));
        while self.external.c.memory.get(i) <= self.external.c.memory.get(fo.last_char()) {
            if self.pdf_fonts.pdf_char_used[f as usize][(self.external.c.memory.get(i) / 8) as usize] as i32 & 1_i32 << self.external.c.memory.get(i) % 8 != 0 && self.avl_find(tx_tree, i.cast::<Void>()).cast::<i32>().is_null() {
                j = self.external.c.memory.xmalloc(4).cast::<i32>();
                self.external.c.memory.set(j, self.external.c.memory.get(i));
                aa = self.avl_probe(tx_tree, j.cast::<Void>());
                assert!(!aa.is_null());
            }
            self.external.c.memory.set(i, self.external.c.memory.get(i) + 1);
        }
        let result = tx_tree;
        self.external.c.memory.leave(frame);
        result
    }

    fn get_char_range(&mut self, fo: Ptr<FoEntry>, f: i32) {
        let mut i: i32 = 0;
        assert!(!fo.is_null());
        i = self.fonts.font_bc[f as usize] as i32;
        'repeat: while i <= self.fonts.font_ec[f as usize] as i32 {
            if self.pdf_fonts.pdf_char_used[f as usize][(i / 8) as usize] as i32 & 1_i32 << i % 8 != 0 {
                break 'repeat;
            }
            i += 1;
        }
        self.external.c.memory.set(fo.first_char(), i);
        i = self.fonts.font_ec[f as usize] as i32;
        'repeat_2: while i >= self.fonts.font_bc[f as usize] as i32 {
            if self.pdf_fonts.pdf_char_used[f as usize][(i / 8) as usize] as i32 & 1_i32 << i % 8 != 0 {
                break 'repeat_2;
            }
            i -= 1;
        }
        self.external.c.memory.set(fo.last_char(), i);
        if self.external.c.memory.get(fo.first_char()) > self.external.c.memory.get(fo.last_char()) || self.pdf_fonts.pdf_char_used[f as usize][(self.external.c.memory.get(fo.first_char()) / 8) as usize] as i32 & 1_i32 << self.external.c.memory.get(fo.first_char()) % 8 == 0 {
            self.external.c.memory.set(fo.last_char(), 0);
            self.external.c.memory.set(fo.first_char(), self.external.c.memory.get(fo.last_char()) + 1);
        }
    }

    fn create_charwidth_array(&mut self, fo: Ptr<FoEntry>, f: i32) {
        let mut i: i32 = 0;
        assert!(!fo.is_null());
        assert!(self.external.c.memory.get(fo.cw()).is_null());
        let value = self.new_cw_entry();
        self.external.c.memory.set(fo.cw(), value);
        let value_2 = self.external.c.memory.xmalloc(1024).cast::<i32>();
        self.external.c.memory.set(self.external.c.memory.get(fo.cw()).width(), value_2);
        i = 0;
        while i < self.external.c.memory.get(fo.first_char()) {
            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(fo.cw()).width()).at(i), 0);
            i += 1;
        }
        i = self.external.c.memory.get(fo.first_char());
        while i <= self.external.c.memory.get(fo.last_char()) {
            let value_3 = self.fonts.get_charwidth(InternalFontNumber(f), i as u8 as i32).0;
            let value_4 = across(self.pdf_output.divide_scaled(Scaled(value_3), Scaled(self.pdf_fonts.pdf_font_size[f as usize].0), 4)).0;
            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(fo.cw()).width()).at(i), value_4);
            i += 1;
        }
        i = self.external.c.memory.get(fo.last_char()) + 1;
        while i < 256 {
            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(fo.cw()).width()).at(i), 0);
            i += 1;
        }
    }

    fn write_charwidth_array(&mut self, fo: Ptr<FoEntry>) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        assert!(!self.external.c.memory.get(fo.cw()).is_null());
        assert!(self.external.c.memory.get(self.external.c.memory.get(fo.cw()).cw_objnum()) == 0);
        let value = across(self.pdf_new_objnum());
        self.external.c.memory.set(self.external.c.memory.get(fo.cw()).cw_objnum(), value);
        across(self.pdf_begin_obj(self.external.c.memory.get(self.external.c.memory.get(fo.cw()).cw_objnum()), 1));
        self.pdf_puts(c!(b"["));
        i = self.external.c.memory.get(fo.first_char());
        while i <= self.external.c.memory.get(fo.last_char()) {
            self.pdf_printf(c!(b"%i"), &[(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(fo.cw()).width()).at(i)) / 10).into()]);
            j = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(fo.cw()).width()).at(i)) % 10;
            if j != 0 {
                self.pdf_printf(c!(b".%i"), &[j.into()]);
            }
            if i != self.external.c.memory.get(fo.last_char()) {
                self.pdf_puts(c!(b" "));
            }
            i += 1;
        }
        self.pdf_puts(c!(b"]\n"));
        across(self.pdf_end_obj());
    }

    fn lookup_fo_entry(&mut self, s: Ptr<i8>) -> Ptr<FoEntry> {
        let frame = self.external.c.memory.enter();
        let fo = self.external.c.memory.local::<FoEntry>(1);
        let fm = self.external.c.memory.local::<FmEntry>(1);
        assert!(!s.is_null());
        self.external.c.memory.set(fm.tfm_name(), s);
        self.external.c.memory.set(fo.fm(), fm);
        if self.external.c.fo_tree.is_null() {
            self.external.c.fo_tree = self.avl_create(COMP_FO_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.fo_tree.is_null());
        }
        let result = self.avl_find(self.external.c.fo_tree, fo.cast::<Void>()).cast::<FoEntry>();
        self.external.c.memory.leave(frame);
        result
    }

    fn register_fo_entry(&mut self, fo: Ptr<FoEntry>) {
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        if self.external.c.fo_tree.is_null() {
            self.external.c.fo_tree = self.avl_create(COMP_FO_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.fo_tree.is_null());
        }
        assert!(!fo.is_null());
        assert!(!self.external.c.memory.get(fo.fm()).is_null());
        assert!(!self.external.c.memory.get(self.external.c.memory.get(fo.fm()).tfm_name()).is_null());
        assert!(self.lookup_fo_entry(self.external.c.memory.get(self.external.c.memory.get(fo.fm()).tfm_name())).is_null());
        aa = self.avl_probe(self.external.c.fo_tree, fo.cast::<Void>());
        assert!(!aa.is_null());
    }

    fn write_fontfile(&mut self, fd: Ptr<FdEntry>) {
        assert!(self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 1 != 0);
        if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 16 != 0 {
            self.writet1(fd);
        } else if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 32 != 0 {
            self.writettf(fd);
        } else if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 64 != 0 {
            self.writeotf(fd);
        } else {
            unreachable!();
        }
        if self.external.c.memory.get(fd.ff_found()) == 0 {
            return;
        }
        assert!(self.external.c.memory.get(fd.ff_objnum()) == 0);
        let value = across(self.pdf_new_objnum());
        self.external.c.memory.set(fd.ff_objnum(), value);
        across(self.pdf_begin_dict(self.external.c.memory.get(fd.ff_objnum()), 0));
        if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 16 != 0 {
            self.pdf_printf(c!(b"/Length1 %i\n/Length2 %i\n/Length3 %i\n"), &[self.external.c.t1_length1.into(), self.external.c.t1_length2.into(), self.external.c.t1_length3.into()]);
        } else if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 32 != 0 {
            self.pdf_printf(c!(b"/Length1 %i\n"), &[self.external.c.ttf_length.into()]);
        } else if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 64 != 0 {
            self.pdf_puts(c!(b"/Subtype /Type1C\n"));
        } else {
            unreachable!();
        }
        across(self.pdf_begin_stream());
        self.fb_flush();
        across(self.pdf_end_stream());
    }

    fn write_fontdescriptor(&mut self, fd: Ptr<FdEntry>) {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut glyph: Ptr<i8> = Ptr::null();
        let mut fd_flags: i32 = 0;
        assert!(!fd.is_null() && !self.external.c.memory.get(fd.fm()).is_null());
        if !self.external.c.memory.get(self.external.c.memory.get(fd.fm()).ff_name()).is_null() {
            self.write_fontfile(fd);
        }
        if self.external.c.memory.get(fd.fn_objnum()) != 0 {
            self.write_fontname_object(fd);
        }
        if self.external.c.memory.get(fd.fd_objnum()) == 0 {
            let value = across(self.pdf_new_objnum());
            self.external.c.memory.set(fd.fd_objnum(), value);
        }
        across(self.pdf_begin_dict(self.external.c.memory.get(fd.fd_objnum()), 1));
        self.pdf_puts(c!(b"/Type /FontDescriptor\n"));
        self.write_fontname(fd, c!(b"FontName"));
        if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).fd_flags()) != -1 {
            fd_flags = self.external.c.memory.get(self.external.c.memory.get(fd.fm()).fd_flags());
        } else if self.external.c.memory.get(fd.ff_found()) != 0 {
            fd_flags = 4;
        } else {
            fd_flags = if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 4 != 0 {
                let value_2 = self.check_std_t1font(self.external.c.memory.get(self.external.c.memory.get(fd.fm()).ps_name()));
                self.external.c.memory.get(self.external.c.write_fontdescriptor_std_flags.at(value_2))
            } else { 34 };
            self.pdftex_warn(c!(b"No flags specified for non-embedded font `%s' (%s) (I'm using %i): fix your map entry."), &[(if !self.external.c.memory.get(self.external.c.memory.get(fd.fm()).ps_name()).is_null() { self.external.c.memory.get(self.external.c.memory.get(fd.fm()).ps_name()) } else { c!(b"No name given") }).into(), self.external.c.memory.get(self.external.c.memory.get(fd.fm()).tfm_name()).into(), fd_flags.into()]);
        }
        self.pdf_printf(c!(b"/Flags %i\n"), &[fd_flags.into()]);
        self.write_fontmetrics(fd);
        if self.external.c.memory.get(fd.ff_found()) != 0 {
            if self.equivalents.get_pdf_omit_charset() == 0 && self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 2 != 0 && self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 16 != 0 {
                assert!(!self.external.c.memory.get(fd.gl_tree()).is_null());
                self.avl_t_init(t, self.external.c.memory.get(fd.gl_tree()));
                self.pdf_puts(c!(b"/CharSet ("));
                glyph = self.avl_t_first(t, self.external.c.memory.get(fd.gl_tree())).cast::<i8>();
                while !glyph.is_null() {
                    self.pdf_printf(c!(b"/%s"), &[glyph.into()]);
                    glyph = self.avl_t_next(t).cast::<i8>();
                }
                self.pdf_puts(c!(b")\n"));
            }
            if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 16 != 0 {
                self.pdf_printf(c!(b"/FontFile %i 0 R\n"), &[self.external.c.memory.get(fd.ff_objnum()).into()]);
            } else if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 32 != 0 {
                self.pdf_printf(c!(b"/FontFile2 %i 0 R\n"), &[self.external.c.memory.get(fd.ff_objnum()).into()]);
            } else if self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 64 != 0 {
                self.pdf_printf(c!(b"/FontFile3 %i 0 R\n"), &[self.external.c.memory.get(fd.ff_objnum()).into()]);
            } else {
                unreachable!();
            }
        }
        across(self.pdf_end_dict());
        self.external.c.memory.leave(frame);
    }

    fn write_fontdescriptors(&mut self) {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut fd: Ptr<FdEntry> = Ptr::null();
        if self.external.c.fd_tree.is_null() {
            self.external.c.memory.leave(frame);
            return;
        }
        self.avl_t_init(t, self.external.c.fd_tree);
        fd = self.avl_t_first(t, self.external.c.fd_tree).cast::<FdEntry>();
        while !fd.is_null() {
            self.write_fontdescriptor(fd);
            fd = self.avl_t_next(t).cast::<FdEntry>();
        }
        self.external.c.memory.leave(frame);
    }

    fn write_fontdictionary(&mut self, fo: Ptr<FoEntry>) {
        assert!(!fo.is_null());
        assert!(!self.external.c.memory.get(fo.fm()).is_null());
        assert!(self.external.c.memory.get(fo.fo_objnum()) != 0);
        assert!(self.external.c.memory.get(fo.tex_font()) != 0);
        if self.pdf_page.fixed_gen_tounicode > 0 && !self.external.c.memory.get(fo.fd()).is_null() && i32::from(self.pdf_fonts.pdf_font_nobuiltin_tounicode[self.external.c.memory.get(fo.tex_font()) as usize]) == 0 || !(!self.external.c.memory.get(fo.fd()).is_null() && !self.external.c.memory.get(self.external.c.memory.get(fo.fm()).tfm_name()).is_null() && self.external.c.memory.strcmp(self.external.c.memory.get(self.external.c.memory.get(fo.fm()).tfm_name()), c!(b"dummy-space")) != 0) {
            if !self.external.c.memory.get(fo.fe()).is_null() {
                let value = self.write_tounicode(self.external.c.memory.get(self.external.c.memory.get(fo.fe()).glyph_names()), self.external.c.memory.get(self.external.c.memory.get(fo.fm()).tfm_name()), self.external.c.memory.get(self.external.c.memory.get(fo.fe()).name()));
                self.external.c.memory.set(fo.tounicode_objnum(), value);
            } else if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 16 != 0 {
                if self.external.c.memory.get(self.external.c.memory.get(fo.fd()).builtin_glyph_names()).is_null() {
                    self.pdftex_fail(c!(b"builtin glyph names is empty"), &[]);
                }
                let value_2 = self.write_tounicode(self.external.c.memory.get(self.external.c.memory.get(fo.fd()).builtin_glyph_names()), self.external.c.memory.get(self.external.c.memory.get(fo.fm()).tfm_name()), Ptr::null());
                self.external.c.memory.set(fo.tounicode_objnum(), value_2);
            }
        }
        across(self.pdf_begin_dict(self.external.c.memory.get(fo.fo_objnum()), 1));
        self.pdf_puts(c!(b"/Type /Font\n"));
        self.pdf_puts(c!(b"/Subtype /"));
        if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 16 != 0 {
            self.pdf_printf(c!(b"%s\n"), &[c!(b"Type1").into()]);
        } else if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 32 != 0 {
            self.pdf_printf(c!(b"%s\n"), &[c!(b"TrueType").into()]);
        } else if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 64 != 0 {
            self.pdf_printf(c!(b"%s\n"), &[c!(b"Type1").into()]);
        } else {
            unreachable!();
        }
        assert!(!self.external.c.memory.get(fo.fd()).is_null() && self.external.c.memory.get(self.external.c.memory.get(fo.fd()).fd_objnum()) != 0);
        self.write_fontname(self.external.c.memory.get(fo.fd()), c!(b"BaseFont"));
        self.pdf_printf(c!(b"/FontDescriptor %i 0 R\n"), &[self.external.c.memory.get(self.external.c.memory.get(fo.fd()).fd_objnum()).into()]);
        assert!(!self.external.c.memory.get(fo.cw()).is_null());
        self.pdf_printf(c!(b"/FirstChar %i\n/LastChar %i\n/Widths %i 0 R\n"), &[self.external.c.memory.get(fo.first_char()).into(), self.external.c.memory.get(fo.last_char()).into(), self.external.c.memory.get(self.external.c.memory.get(fo.cw()).cw_objnum()).into()]);
        if (self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 16 != 0 || self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 64 != 0) && !self.external.c.memory.get(fo.fe()).is_null() && self.external.c.memory.get(self.external.c.memory.get(fo.fe()).fe_objnum()) != 0 {
            self.pdf_printf(c!(b"/Encoding %i 0 R\n"), &[self.external.c.memory.get(self.external.c.memory.get(fo.fe()).fe_objnum()).into()]);
        }
        if self.external.c.memory.get(fo.tounicode_objnum()) != 0 {
            self.pdf_printf(c!(b"/ToUnicode %i 0 R\n"), &[self.external.c.memory.get(fo.tounicode_objnum()).into()]);
        }
        if i32::from(self.pdf_fonts.pdf_font_attr[self.external.c.memory.get(fo.tex_font()) as usize]) != self.getnullstr() {
            across(self.pdf_print(StrNumber(i32::from(self.pdf_fonts.pdf_font_attr[self.external.c.memory.get(fo.tex_font()) as usize]))));
            self.pdf_puts(c!(b"\n"));
        }
        across(self.pdf_end_dict());
    }

    fn write_fontdictionaries(&mut self) {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut fo: Ptr<FoEntry> = Ptr::null();
        if self.external.c.fo_tree.is_null() {
            self.external.c.memory.leave(frame);
            return;
        }
        self.avl_t_init(t, self.external.c.fo_tree);
        fo = self.avl_t_first(t, self.external.c.fo_tree).cast::<FoEntry>();
        while !fo.is_null() {
            self.write_fontdictionary(fo);
            fo = self.avl_t_next(t).cast::<FoEntry>();
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn writefontstuff(&mut self) {
        self.write_fontdescriptors();
        self.write_fontencodings();
        self.write_fontdictionaries();
    }

    fn create_fontdictionary(&mut self, fm: Ptr<FmEntry>, font_objnum: i32, f: i32) {
        let fo: Ptr<FoEntry> = self.new_fo_entry();
        self.get_char_range(fo, f);
        assert!(self.external.c.memory.get(fo.last_char()) >= self.external.c.memory.get(fo.first_char()));
        self.external.c.memory.set(fo.fm(), fm);
        self.external.c.memory.set(fo.fo_objnum(), font_objnum);
        self.external.c.memory.set(fo.tex_font(), f);
        if !self.external.c.memory.get(self.external.c.memory.get(fo.fm()).encname()).is_null() {
            let value = self.get_fe_entry(self.external.c.memory.get(self.external.c.memory.get(fo.fm()).encname()));
            self.external.c.memory.set(fo.fe(), value);
            if !self.external.c.memory.get(fo.fe()).is_null() && (self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 16 != 0 || self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 64 != 0) {
                if self.external.c.memory.get(self.external.c.memory.get(fo.fe()).fe_objnum()) == 0 {
                    let value_2 = across(self.pdf_new_objnum());
                    self.external.c.memory.set(self.external.c.memory.get(fo.fe()).fe_objnum(), value_2);
                }
                let value_3 = self.mark_chars(fo, self.external.c.memory.get(self.external.c.memory.get(fo.fe()).tx_tree()), f);
                self.external.c.memory.set(self.external.c.memory.get(fo.fe()).tx_tree(), value_3);
            }
        }
        if !self.external.c.memory.get(self.external.c.memory.get(fo.fm()).ff_name()).is_null() {
            if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 16 != 0 {
                let value_4 = self.lookup_fontdescriptor(fo);
                self.external.c.memory.set(fo.fd(), value_4);
                if value_4.is_null() {
                    self.create_fontdescriptor(fo, f);
                    self.register_fd_entry(self.external.c.memory.get(fo.fd()));
                }
            } else {
                self.create_fontdescriptor(fo, f);
            }
            self.create_charwidth_array(fo, f);
            self.write_charwidth_array(fo);
            if !self.external.c.memory.get(fo.fe()).is_null() {
                self.mark_reenc_glyphs(fo, f);
                if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 16 == 0 {
                    assert!(self.external.c.memory.get(self.external.c.memory.get(fo.fd()).tx_tree()).is_null());
                    let value_5 = self.mark_chars(fo, self.external.c.memory.get(self.external.c.memory.get(fo.fd()).tx_tree()), f);
                    self.external.c.memory.set(self.external.c.memory.get(fo.fd()).tx_tree(), value_5);
                    if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 32 != 0 {
                        self.external.c.memory.set(self.external.c.memory.get(fo.fd()).write_ttf_glyph_names(), 1);
                    }
                }
            } else {
                let value_6 = self.mark_chars(fo, self.external.c.memory.get(self.external.c.memory.get(fo.fd()).tx_tree()), f);
                self.external.c.memory.set(self.external.c.memory.get(fo.fd()).tx_tree(), value_6);
            }
            if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 16 == 0 {
                self.write_fontdescriptor(self.external.c.memory.get(fo.fd()));
            }
        } else {
            self.create_charwidth_array(fo, f);
            self.write_charwidth_array(fo);
            self.create_fontdescriptor(fo, f);
            self.write_fontdescriptor(self.external.c.memory.get(fo.fd()));
            if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 4 == 0 {
                self.pdftex_warn(c!(b"font `%s' is not a standard font; I suppose it is available to your PDF viewer then"), &[self.external.c.memory.get(self.external.c.memory.get(fo.fm()).ps_name()).into()]);
            }
        }
        if self.external.c.memory.get(self.external.c.memory.get(fo.fm()).type_()) as i32 & 16 != 0 {
            self.register_fo_entry(fo);
        } else {
            self.write_fontdictionary(fo);
        }
    }

    fn font_is_used(&mut self, f: i32) -> i32 {
        let mut i: i32 = 0;
        let mut s: i32 = 0;
        i = self.fonts.font_bc[f as usize] as i32;
        'repeat: while i <= self.fonts.font_ec[f as usize] as i32 {
            if self.pdf_fonts.pdf_char_used[f as usize][(i / 8) as usize] as i32 & 1_i32 << i % 8 != 0 {
                break 'repeat;
            }
            i += 1;
        }
        s = i;
        i = self.fonts.font_ec[f as usize] as i32;
        'repeat_2: while i >= self.fonts.font_bc[f as usize] as i32 {
            if self.pdf_fonts.pdf_char_used[f as usize][(i / 8) as usize] as i32 & 1_i32 << i % 8 != 0 {
                break 'repeat_2;
            }
            i -= 1;
        }
        if s > i {
            return 0;
        } else {
            return 1;
        }
    }

    pub(crate) fn dopdffont(&mut self, font_objnum: i32, f: i32) {
        let mut fm: Ptr<FmEntry> = Ptr::null();
        if self.font_is_used(f) == 0 {
            return;
        }
        fm = if self.c_hasfmentry(f) != 0 { Ptr::<i32>::to(self.pdf_fonts.pdf_font_map[f as usize] as u32).cast::<FmEntry>() } else { Ptr::null() };
        if fm.is_null() || self.external.c.memory.get(fm.type_()) as i32 & 128 != 0 {
            self.writet3(fm, font_objnum, f);
        } else {
            self.create_fontdictionary(fm, font_objnum, f);
        }
    }
}
