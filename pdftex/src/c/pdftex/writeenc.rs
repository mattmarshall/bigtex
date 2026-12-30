//! From `writeenc`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn comp_fe_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(self.external.c.memory.get(pa.cast::<FeEntry>().name()), self.external.c.memory.get(pb.cast::<FeEntry>().name()))
    }

    fn new_fe_entry(&mut self) -> Ptr<FeEntry> {
        let mut fe: Ptr<FeEntry> = Ptr::null();
        fe = self.external.c.memory.xmalloc(32).cast::<FeEntry>();
        self.external.c.memory.set(fe.name(), Ptr::null());
        self.external.c.memory.set(fe.fe_objnum(), 0);
        self.external.c.memory.set(fe.glyph_names(), Ptr::null());
        self.external.c.memory.set(fe.tx_tree(), Ptr::null());
        fe
    }

    fn lookup_fe_entry(&mut self, s: Ptr<i8>) -> Ptr<FeEntry> {
        let frame = self.external.c.memory.enter();
        let fe = self.external.c.memory.local::<FeEntry>(1);
        assert!(!s.is_null());
        self.external.c.memory.set(fe.name(), s);
        if self.external.c.fe_tree.is_null() {
            self.external.c.fe_tree = self.avl_create(COMP_FE_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.fe_tree.is_null());
        }
        let result = self.avl_find(self.external.c.fe_tree, fe.cast::<Void>()).cast::<FeEntry>();
        self.external.c.memory.leave(frame);
        result
    }

    fn register_fe_entry(&mut self, fe: Ptr<FeEntry>) {
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        if self.external.c.fe_tree.is_null() {
            self.external.c.fe_tree = self.avl_create(COMP_FE_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.fe_tree.is_null());
        }
        assert!(!fe.is_null());
        assert!(!self.external.c.memory.get(fe.name()).is_null());
        assert!(self.lookup_fe_entry(self.external.c.memory.get(fe.name())).is_null());
        aa = self.avl_probe(self.external.c.fe_tree, fe.cast::<Void>());
        assert!(!aa.is_null());
    }

    pub(crate) fn get_fe_entry(&mut self, s: Ptr<i8>) -> Ptr<FeEntry> {
        let mut fe: Ptr<FeEntry> = Ptr::null();
        let mut gl: Ptr<Ptr<i8>> = Ptr::null();
        fe = self.lookup_fe_entry(s);
        if fe.is_null() && {
            gl = self.load_enc_file(s);
            !gl.is_null()
        } {
            fe = self.new_fe_entry();
            self.external.c.memory.set(fe.name(), s);
            self.external.c.memory.set(fe.glyph_names(), gl);
            self.register_fe_entry(fe);
        }
        fe
    }

    pub(crate) fn epdf_write_enc(&mut self, glyph_names: Ptr<Ptr<i8>>, fe_objnum: i32) {
        let mut i: i32 = 0;
        let mut i_old: i32 = 0;
        assert!(!glyph_names.is_null());
        assert!(fe_objnum != 0);
        across(self.pdf_begin_dict(fe_objnum, 1));
        self.pdf_puts(c!(b"/Type /Encoding\n"));
        self.pdf_puts(c!(b"/Differences ["));
        i = 0;
        i_old = -2;
        while i < 256 {
            if self.external.c.memory.get(glyph_names.at(i)) != self.external.c.notdef {
                if i == i_old + 1 {
                    self.pdf_printf(c!(b"/%s"), &[self.external.c.memory.get(glyph_names.at(i)).into()]);
                } else if i_old == -2 {
                    self.pdf_printf(c!(b"%i/%s"), &[i.into(), self.external.c.memory.get(glyph_names.at(i)).into()]);
                } else {
                    self.pdf_printf(c!(b" %i/%s"), &[i.into(), self.external.c.memory.get(glyph_names.at(i)).into()]);
                }
                i_old = i;
            }
            i += 1;
        }
        self.pdf_puts(c!(b"]\n"));
        across(self.pdf_end_dict());
    }

    fn write_enc(&mut self, glyph_names: Ptr<Ptr<i8>>, tx_tree: Ptr<AvlTable>, fe_objnum: i32) {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut i_old: i32 = 0;
        let mut p: Ptr<i32> = Ptr::null();
        assert!(!glyph_names.is_null());
        assert!(!tx_tree.is_null());
        assert!(fe_objnum != 0);
        across(self.pdf_begin_dict(fe_objnum, 1));
        self.pdf_puts(c!(b"/Type /Encoding\n"));
        self.pdf_puts(c!(b"/Differences ["));
        self.avl_t_init(t, tx_tree);
        i_old = -2;
        p = self.avl_t_first(t, tx_tree).cast::<i32>();
        while !p.is_null() {
            if self.external.c.memory.get(p) == i_old + 1 {
                self.pdf_printf(c!(b"/%s"), &[self.external.c.memory.get(glyph_names.at(self.external.c.memory.get(p))).into()]);
            } else if i_old == -2 {
                self.pdf_printf(c!(b"%i/%s"), &[self.external.c.memory.get(p).into(), self.external.c.memory.get(glyph_names.at(self.external.c.memory.get(p))).into()]);
            } else {
                self.pdf_printf(c!(b" %i/%s"), &[self.external.c.memory.get(p).into(), self.external.c.memory.get(glyph_names.at(self.external.c.memory.get(p))).into()]);
            }
            i_old = self.external.c.memory.get(p);
            p = self.avl_t_next(t).cast::<i32>();
        }
        self.pdf_puts(c!(b"]\n"));
        across(self.pdf_end_dict());
        self.external.c.memory.leave(frame);
    }

    fn write_fontencoding(&mut self, fe: Ptr<FeEntry>) {
        assert!(!fe.is_null());
        self.write_enc(self.external.c.memory.get(fe.glyph_names()), self.external.c.memory.get(fe.tx_tree()), self.external.c.memory.get(fe.fe_objnum()));
    }

    pub(crate) fn write_fontencodings(&mut self) {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut fe: Ptr<FeEntry> = Ptr::null();
        if self.external.c.fe_tree.is_null() {
            self.external.c.memory.leave(frame);
            return;
        }
        self.avl_t_init(t, self.external.c.fe_tree);
        fe = self.avl_t_first(t, self.external.c.fe_tree).cast::<FeEntry>();
        while !fe.is_null() {
            if self.external.c.memory.get(fe.fe_objnum()) != 0 {
                self.write_fontencoding(fe);
            }
            fe = self.avl_t_next(t).cast::<FeEntry>();
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn destroy_fe_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>) {
        let mut p: Ptr<FeEntry> = Ptr::null();
        let mut i: i32 = 0;
        p = pa.cast::<FeEntry>();
        if !self.external.c.memory.get(p.name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(p.name()).cast::<Void>());
        }
        self.external.c.memory.set(p.name(), Ptr::null());
        if !self.external.c.memory.get(p.glyph_names()).is_null() {
            i = 0;
            while i < 256 {
                if self.external.c.memory.get(self.external.c.memory.get(p.glyph_names()).at(i)) != self.external.c.notdef {
                    if !self.external.c.memory.get(self.external.c.memory.get(p.glyph_names()).at(i)).is_null() {
                        self.external.c.memory.free(self.external.c.memory.get(self.external.c.memory.get(p.glyph_names()).at(i)).cast::<Void>());
                    }
                    self.external.c.memory.set(self.external.c.memory.get(p.glyph_names()).at(i), Ptr::null());
                }
                i += 1;
            }
        }
        if !self.external.c.memory.get(p.glyph_names()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(p.glyph_names()).cast::<Void>());
        }
        self.external.c.memory.set(p.glyph_names(), Ptr::null());
        if !p.is_null() {
            self.external.c.memory.free(p.cast::<Void>());
        }
        p = Ptr::null();
    }

    pub(crate) fn enc_free(&mut self) {
        if !self.external.c.fe_tree.is_null() {
            self.avl_destroy(self.external.c.fe_tree, DESTROY_FE_ENTRY);
        }
        self.external.c.fe_tree = Ptr::null();
    }
}
