//! From `epdf`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn is_subsetable(&mut self, fm: Ptr<FmEntry>) -> i32 {
        assert!(self.external.c.memory.get(fm.type_()) as i32 & 1 != 0);
        i32::from(self.external.c.memory.get(fm.type_()) as i32 & 2 != 0)
    }

    pub(crate) fn epdf_create_fontdescriptor(&mut self, fm: Ptr<FmEntry>, stemV: i32) -> Ptr<FdEntry> {
        let mut fd: Ptr<FdEntry> = Ptr::null();
        fd = self.lookup_fd_entry(self.external.c.memory.get(fm.ff_name()), self.external.c.memory.get(fm.slant()), self.external.c.memory.get(fm.extend()));
        if fd.is_null() {
            self.external.c.memory.set(fm.in_use(), 1);
            fd = self.new_fd_entry();
            self.external.c.memory.set(fd.fm(), fm);
            self.register_fd_entry(fd);
            let value = across(self.pdf_new_objnum());
            self.external.c.memory.set(fd.fd_objnum(), value);
            assert!(!self.external.c.memory.get(fm.ps_name()).is_null());
            let value_2 = self.external.c.memory.xstrdup(self.external.c.memory.get(fm.ps_name()));
            self.external.c.memory.set(fd.fontname(), value_2);
            self.external.c.memory.set(fd.font_dim().at(4).val(), stemV);
            self.external.c.memory.set(fd.font_dim().at(4).set(), 1);
            let value_3 = self.avl_create(COMP_STRING_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            self.external.c.memory.set(fd.gl_tree(), value_3);
            assert!(!self.external.c.memory.get(fd.gl_tree()).is_null());
        }
        fd
    }

    pub(crate) fn get_fd_objnum(&mut self, fd: Ptr<FdEntry>) -> i32 {
        assert!(self.external.c.memory.get(fd.fd_objnum()) != 0);
        self.external.c.memory.get(fd.fd_objnum())
    }

    pub(crate) fn get_fn_objnum(&mut self, fd: Ptr<FdEntry>) -> i32 {
        if self.external.c.memory.get(fd.fn_objnum()) == 0 {
            let value = across(self.pdf_new_objnum());
            self.external.c.memory.set(fd.fn_objnum(), value);
        }
        self.external.c.memory.get(fd.fn_objnum())
    }

    pub(crate) fn epdf_mark_glyphs(&mut self, fd: Ptr<FdEntry>, mut charset: Ptr<i8>) {
        let mut p: Ptr<i8> = Ptr::null();
        let mut q: Ptr<i8> = Ptr::null();
        let mut s: Ptr<i8> = Ptr::null();
        let mut glyph: Ptr<i8> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        if charset.is_null() {
            return;
        }
        assert!(!fd.is_null());
        while self.external.c.memory.get(charset) as i32 == b' ' as i32 || self.external.c.memory.get(charset) as i32 == b'\t' as i32 || self.external.c.memory.get(charset) as i32 == b'\n' as i32 || self.external.c.memory.get(charset) as i32 == b'\r' as i32 || self.external.c.memory.get(charset) as i32 == b'\x0c' as i32 {
            charset = charset.at(1);
        }
        s = charset.at(1);
        let value = self.external.c.memory.strlen(charset);
        q = charset.at(value);
        while s < q {
            p = s;
            while self.external.c.memory.get(p) as i32 != b'\0' as i32 && self.external.c.memory.get(p) as i32 != b'/' as i32 && !(self.external.c.memory.get(p) as i32 == b' ' as i32 || self.external.c.memory.get(p) as i32 == b'\t' as i32 || self.external.c.memory.get(p) as i32 == b'\n' as i32 || self.external.c.memory.get(p) as i32 == b'\r' as i32 || self.external.c.memory.get(p) as i32 == b'\x0c' as i32) {
                p = p.at(1);
            }
            if self.external.c.memory.get(p) as i32 == b' ' as i32 || self.external.c.memory.get(p) as i32 == b'\t' as i32 || self.external.c.memory.get(p) as i32 == b'\n' as i32 || self.external.c.memory.get(p) as i32 == b'\r' as i32 || self.external.c.memory.get(p) as i32 == b'\x0c' as i32 {
                self.external.c.memory.set(p, b'\0' as i8);
                p = p.at(1);
                while self.external.c.memory.get(p) as i32 == b' ' as i32 || self.external.c.memory.get(p) as i32 == b'\t' as i32 || self.external.c.memory.get(p) as i32 == b'\n' as i32 || self.external.c.memory.get(p) as i32 == b'\r' as i32 || self.external.c.memory.get(p) as i32 == b'\x0c' as i32 {
                    p = p.at(1);
                }
            }
            self.external.c.memory.set(p, b'\0' as i8);
            if self.avl_find(self.external.c.memory.get(fd.gl_tree()), s.cast::<Void>()).cast::<i8>().is_null() {
                glyph = self.external.c.memory.xstrdup(s);
                aa = self.avl_probe(self.external.c.memory.get(fd.gl_tree()), glyph.cast::<Void>());
                assert!(!aa.is_null());
            }
            s = p.at(1);
        }
    }

    pub(crate) fn embed_whole_font(&mut self, fd: Ptr<FdEntry>) {
        self.external.c.memory.set(fd.all_glyphs(), 1);
    }

    pub(crate) fn epdf_free(&mut self) {
        self.epdf_check_mem();
    }
}
