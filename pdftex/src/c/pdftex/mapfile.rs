//! From `mapfile`.

use crate::Tex;
use crate::strings::StrNumber;
use crate::memory::Pointer;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn new_fm_entry(&mut self) -> Ptr<FmEntry> {
        let mut fm: Ptr<FmEntry> = Ptr::null();
        fm = self.external.c.memory.xmalloc(80).cast::<FmEntry>();
        self.external.c.memory.set(fm.tfm_name(), Ptr::null());
        self.external.c.memory.set(fm.sfd_name(), Ptr::null());
        self.external.c.memory.set(fm.ps_name(), Ptr::null());
        self.external.c.memory.set(fm.fd_flags(), -1);
        self.external.c.memory.set(fm.ff_name(), Ptr::null());
        self.external.c.memory.set(fm.encname(), Ptr::null());
        self.external.c.memory.set(fm.type_(), 0);
        self.external.c.memory.set(fm.slant(), 0);
        self.external.c.memory.set(fm.extend(), 0);
        self.external.c.memory.set(fm.links(), 0);
        self.external.c.memory.set(fm.pid(), -1);
        self.external.c.memory.set(fm.eid(), -1);
        self.external.c.memory.set(fm.subfont(), Ptr::null());
        self.external.c.memory.set(fm.in_use(), 0);
        fm
    }

    pub(crate) fn delete_fm_entry(&mut self, mut fm: Ptr<FmEntry>) {
        if !self.external.c.memory.get(fm.tfm_name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(fm.tfm_name()).cast::<Void>());
        }
        self.external.c.memory.set(fm.tfm_name(), Ptr::null());
        if !self.external.c.memory.get(fm.sfd_name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(fm.sfd_name()).cast::<Void>());
        }
        self.external.c.memory.set(fm.sfd_name(), Ptr::null());
        if !self.external.c.memory.get(fm.ps_name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(fm.ps_name()).cast::<Void>());
        }
        self.external.c.memory.set(fm.ps_name(), Ptr::null());
        if !self.external.c.memory.get(fm.ff_name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(fm.ff_name()).cast::<Void>());
        }
        self.external.c.memory.set(fm.ff_name(), Ptr::null());
        if !fm.is_null() {
            self.external.c.memory.free(fm.cast::<Void>());
        }
        fm = Ptr::null();
    }

    fn new_ff_entry(&mut self) -> Ptr<FfEntry> {
        let mut ff: Ptr<FfEntry> = Ptr::null();
        ff = self.external.c.memory.xmalloc(16).cast::<FfEntry>();
        self.external.c.memory.set(ff.ff_name(), Ptr::null());
        self.external.c.memory.set(ff.ff_path(), Ptr::null());
        ff
    }

    fn delete_ff_entry(&mut self, mut ff: Ptr<FfEntry>) {
        if !self.external.c.memory.get(ff.ff_name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(ff.ff_name()).cast::<Void>());
        }
        self.external.c.memory.set(ff.ff_name(), Ptr::null());
        if !self.external.c.memory.get(ff.ff_path()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(ff.ff_path()).cast::<Void>());
        }
        self.external.c.memory.set(ff.ff_path(), Ptr::null());
        if !ff.is_null() {
            self.external.c.memory.free(ff.cast::<Void>());
        }
        ff = Ptr::null();
    }

    fn dummy_fm_entry(&mut self) -> Ptr<FmEntry> {
        self.external.c.dummy_fm_entry_const_fm_entry
    }

    pub(crate) fn comp_fm_entry_tfm(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(self.external.c.memory.get(pa.cast::<FmEntry>().tfm_name()), self.external.c.memory.get(pb.cast::<FmEntry>().tfm_name()))
    }

    pub(crate) fn comp_fm_entry_ps(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        let mut i: i32 = 0;
        let p1: Ptr<FmEntry> = pa.cast::<FmEntry>();
        let p2: Ptr<FmEntry> = pb.cast::<FmEntry>();
        assert!(!self.external.c.memory.get(p1.ps_name()).is_null() && !self.external.c.memory.get(p2.ps_name()).is_null());
        i = self.external.c.memory.strcmp(self.external.c.memory.get(p1.ps_name()), self.external.c.memory.get(p2.ps_name()));
        if i != 0 {
            return i;
        }
        if self.external.c.memory.get(p1.slant()) > self.external.c.memory.get(p2.slant()) {
            return 1;
        }
        if self.external.c.memory.get(p1.slant()) < self.external.c.memory.get(p2.slant()) {
            return -1;
        }
        if self.external.c.memory.get(p1.extend()) > self.external.c.memory.get(p2.extend()) {
            return 1;
        }
        if self.external.c.memory.get(p1.extend()) < self.external.c.memory.get(p2.extend()) {
            return -1;
        }
        0
    }

    pub(crate) fn comp_ff_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(self.external.c.memory.get(pa.cast::<FfEntry>().ff_name()), self.external.c.memory.get(pb.cast::<FfEntry>().ff_name()))
    }

    fn create_avl_trees(&mut self) {
        assert!(self.external.c.tfm_tree.is_null());
        self.external.c.tfm_tree = self.avl_create(COMP_FM_ENTRY_TFM, Ptr::null(), self.external.c.avl_xallocator);
        assert!(!self.external.c.tfm_tree.is_null());
        assert!(self.external.c.ps_tree.is_null());
        self.external.c.ps_tree = self.avl_create(COMP_FM_ENTRY_PS, Ptr::null(), self.external.c.avl_xallocator);
        assert!(!self.external.c.ps_tree.is_null());
        assert!(self.external.c.ff_tree.is_null());
        self.external.c.ff_tree = self.avl_create(COMP_FF_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
        assert!(!self.external.c.ff_tree.is_null());
        assert!(self.external.c.encname_tree.is_null());
        self.external.c.encname_tree = self.avl_create(COMP_STRING_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
        assert!(!self.external.c.encname_tree.is_null());
    }

    pub(crate) fn avl_do_entry(&mut self, fm: Ptr<FmEntry>, mode: i32) -> i32 {
        let mut p: Ptr<FmEntry> = Ptr::null();
        let mut a: Ptr<Void> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        let mut suppress_warn: i32 = 0;
        suppress_warn = i32::from(self.equivalents.get_pdf_suppress_warning_dup_map() > 0);
        'exit: {
            if self.external.c.memory.strcmp(self.external.c.memory.get(fm.tfm_name()), self.external.c.nontfm) != 0 {
                p = self.avl_find(self.external.c.tfm_tree, fm.cast::<Void>()).cast::<FmEntry>();
                if !p.is_null() {
                    match mode {
                        0 => {
                            if suppress_warn == 0 {
                                self.pdftex_warn(c!(b"fontmap entry for `%s' already exists, duplicates ignored"), &[self.external.c.memory.get(fm.tfm_name()).into()]);
                            }
                            break 'exit;
                        }
                        1 | 2 => {
                            if self.external.c.memory.get(p.in_use()) != 0 {
                                self.pdftex_warn(c!(b"fontmap entry for `%s' has been used, replace/delete not allowed"), &[self.external.c.memory.get(fm.tfm_name()).into()]);
                                break 'exit;
                            }
                            a = self.avl_delete(self.external.c.tfm_tree, p.cast::<Void>());
                            assert!(!a.is_null());
                            self.external.c.memory.set(p.links(), (self.external.c.memory.get(p.links()) as i32 & -2) as u16);
                            if self.external.c.memory.get(p.links()) as i32 & 2 == 0 {
                                self.delete_fm_entry(p);
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                }
                if mode != 2 {
                    aa = self.avl_probe(self.external.c.tfm_tree, fm.cast::<Void>());
                    assert!(!aa.is_null());
                    self.external.c.memory.set(fm.links(), (self.external.c.memory.get(fm.links()) as i32 | 1) as u16);
                }
            }
            if !self.external.c.memory.get(fm.ps_name()).is_null() {
                p = self.avl_find(self.external.c.ps_tree, fm.cast::<Void>()).cast::<FmEntry>();
                if !p.is_null() {
                    match mode {
                        0 => {
                            break 'exit;
                        }
                        1 | 2 => {
                            if self.external.c.memory.get(p.in_use()) != 0 {
                                break 'exit;
                            }
                            a = self.avl_delete(self.external.c.ps_tree, p.cast::<Void>());
                            assert!(!a.is_null());
                            self.external.c.memory.set(p.links(), (self.external.c.memory.get(p.links()) as i32 & -3) as u16);
                            if self.external.c.memory.get(p.links()) as i32 & 1 == 0 {
                                self.delete_fm_entry(p);
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                }
                if mode != 2 && (!self.external.c.memory.get(fm.ff_name()).is_null() && self.external.c.memory.get(fm.type_()) as i32 & 16 != 0) && self.external.c.memory.get(fm.type_()) as i32 & 1 != 0 {
                    aa = self.avl_probe(self.external.c.ps_tree, fm.cast::<Void>());
                    assert!(!aa.is_null());
                    self.external.c.memory.set(fm.links(), (self.external.c.memory.get(fm.links()) as i32 | 2) as u16);
                }
            }
        }
        if self.external.c.memory.get(fm.links()) as i32 & 1 == 0 && self.external.c.memory.get(fm.links()) as i32 & 2 == 0 {
            return 1;
        } else {
            return 0;
        }
    }

    fn add_encname(&mut self, s: Ptr<i8>) -> Ptr<i8> {
        let mut p: Ptr<i8> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        assert!(!s.is_null());
        assert!(!self.external.c.encname_tree.is_null());
        p = self.avl_find(self.external.c.encname_tree, s.cast::<Void>()).cast::<i8>();
        if p.is_null() {
            p = self.external.c.memory.xstrdup(s);
            aa = self.avl_probe(self.external.c.encname_tree, p.cast::<Void>());
            assert!(!aa.is_null());
        }
        p
    }

    fn check_fm_entry(&mut self, fm: Ptr<FmEntry>, warn: i32) -> i32 {
        let mut a: i32 = 0;
        assert!(!fm.is_null());
        assert!(!self.external.c.memory.get(fm.tfm_name()).is_null());
        if !self.external.c.memory.get(fm.ff_name()).is_null() && self.external.c.memory.get(fm.type_()) as i32 & 1 == 0 {
            if warn != 0 {
                self.pdftex_warn(c!(b"ambiguous entry for `%s': font file present but not included, will be treated as font file not present"), &[self.external.c.memory.get(fm.tfm_name()).into()]);
            }
            if !self.external.c.memory.get(fm.ff_name()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(fm.ff_name()).cast::<Void>());
            }
            self.external.c.memory.set(fm.ff_name(), Ptr::null());
        }
        if self.external.c.memory.get(self.external.c.memory.get(fm.tfm_name())) as i32 == b'\0' as i32 {
            if warn != 0 {
                self.pdftex_warn(c!(b"invalid map entry: tfm missing"), &[]);
            }
            a += 1;
        }
        if self.external.c.memory.get(fm.type_()) as i32 & 32 != 0 && !self.external.c.memory.get(fm.encname()).is_null() && self.external.c.memory.get(fm.type_()) as i32 & 2 == 0 {
            if warn != 0 {
                self.pdftex_warn(c!(b"invalid entry for `%s': only subsetted TrueType fonts can be reencoded"), &[self.external.c.memory.get(fm.tfm_name()).into()]);
            }
            a += 2;
        }
        if (self.external.c.memory.get(fm.slant()) != 0 || self.external.c.memory.get(fm.extend()) != 0) && (self.external.c.memory.strlen(self.external.c.memory.get(fm.tfm_name())) == 0 || !(!self.external.c.memory.get(fm.ff_name()).is_null() && self.external.c.memory.get(fm.type_()) as i32 & 16 != 0 && self.external.c.memory.get(fm.type_()) as i32 & 1 != 0)) {
            if warn != 0 {
                self.pdftex_warn(c!(b"invalid entry for `%s': SlantFont/ExtendFont can be used only with embedded Type1 fonts"), &[self.external.c.memory.get(fm.tfm_name()).into()]);
            }
            a += 4;
        }
        if (if self.external.c.memory.get(fm.slant()) >= 0 { self.external.c.memory.get(fm.slant()) } else { -self.external.c.memory.get(fm.slant()) }) > 1000 {
            if warn != 0 {
                self.pdftex_warn(c!(b"invalid entry for `%s': SlantFont value too big: %g"), &[self.external.c.memory.get(fm.tfm_name()).into(), (self.external.c.memory.get(fm.slant()) as f64 / 1000.0).into()]);
            }
            a += 8;
        }
        if (if self.external.c.memory.get(fm.extend()) >= 0 { self.external.c.memory.get(fm.extend()) } else { -self.external.c.memory.get(fm.extend()) }) > 2000 {
            if warn != 0 {
                self.pdftex_warn(c!(b"invalid entry for `%s': ExtendFont value too big: %g"), &[self.external.c.memory.get(fm.tfm_name()).into(), (self.external.c.memory.get(fm.extend()) as f64 / 1000.0).into()]);
            }
            a += 16;
        }
        if self.external.c.memory.get(fm.pid()) as i32 != -1 && !(self.external.c.memory.get(fm.type_()) as i32 & 32 != 0 && self.external.c.memory.get(fm.type_()) as i32 & 2 != 0 && self.external.c.memory.get(fm.encname()).is_null()) {
            if warn != 0 {
                self.pdftex_warn(c!(b"invalid entry for `%s': PidEid can be used only with subsetted non-reencoded TrueType fonts"), &[self.external.c.memory.get(fm.tfm_name()).into()]);
            }
            a += 32;
        }
        if !self.external.c.memory.get(fm.ff_name()).is_null() && self.external.c.memory.get(fm.type_()) as i32 & 128 != 0 {
            if warn != 0 {
                self.pdftex_warn(c!(b"invalid entry for `%s': FontFile cannot be specified for bitmap PK font: %s"), &[self.external.c.memory.get(fm.tfm_name()).into(), self.external.c.memory.get(fm.ff_name()).into()]);
            }
            a += 64;
        }
        if !self.external.c.memory.get(fm.ps_name()).is_null() && self.external.c.memory.get(fm.type_()) as i32 & 128 != 0 {
            if warn != 0 {
                self.pdftex_warn(c!(b"invalid entry for `%s': PsName cannot be specified for bitmap PK font: %s"), &[self.external.c.memory.get(fm.tfm_name()).into(), self.external.c.memory.get(fm.ps_name()).into()]);
            }
            a += 128;
        }
        a
    }

    pub(crate) fn check_std_t1font(&mut self, s: Ptr<i8>) -> i32 {
        let mut n: u64 = 0;
        let mut k: i32 = -1;
        assert!(!s.is_null());
        n = self.external.c.memory.strlen(s);
        if n > 21 {
            return -1;
        }
        if n == 12 {
            match self.external.c.memory.get(s) as u8 {
                b'C' => {
                    k = 1;
                }
                b'T' => {
                    k = 11;
                }
                b'Z' => {
                    k = 13;
                }
                _ => {
                    return -1;
                }
            }
        } else {
            k = self.external.c.memory.get(self.external.c.check_std_t1font_index.at(n));
        }
        if k > -1 && self.external.c.memory.strcmp(self.external.c.memory.get(self.external.c.check_std_t1font_std_t1font_names.at(k)), s) == 0 {
            return k;
        }
        -1
    }

    fn fm_scan_line(&mut self) {
        let frame = self.external.c.memory.enter();
        let a = self.external.c.memory.local::<i32>(1);
        let b = self.external.c.memory.local::<i32>(1);
        let c = self.external.c.memory.local::<i32>(1);
        let j = self.external.c.memory.local::<i32>(1);
        let d = self.external.c.memory.local::<f32>(1);
        let fm_line = self.external.c.memory.local::<i8>(1024);
        let buf = self.external.c.memory.local::<i8>(1024);
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut fm: Ptr<FmEntry> = Ptr::null();
        let mut p: Ptr<i8> = Ptr::null();
        let mut q: Ptr<i8> = Ptr::null();
        let mut r: Ptr<i8> = Ptr::null();
        let mut s: Ptr<i8> = Ptr::null();
        u = 0;
        v = 0;
        match self.external.c.memory.get(self.external.c.mitem.type_()) {
            0 => {
                p = fm_line;
                loop {
                    let value = self.xgetc(self.external.c.memory.get(self.external.c.fm_file));
                    self.external.c.memory.set(c, value);
                    if self.external.c.memory.get(c) == 9 {
                        self.external.c.memory.set(c, 32);
                    }
                    if self.external.c.memory.get(c) == 13 || self.external.c.memory.get(c) == -1 {
                        self.external.c.memory.set(c, 10);
                    }
                    if self.external.c.memory.get(c) != b' ' as i32 || p > fm_line && self.external.c.memory.get(p.at(-1)) as i32 != 32 {
                        if (p.since(fm_line) + 1) as u32 > 1024 {
                            self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/mapfile.c").into(), (440_i32).into()]);
                        }
                        let old = p;
                        p = old.at(1);
                        self.external.c.memory.set(old, self.external.c.memory.get(c) as i8);
                    }
                    if self.external.c.memory.get(c) == 10 {
                        break;
                    }
                }
                p = p.at(-1);
                self.external.c.memory.set(p, b'\0' as i8);
                r = fm_line;
            }
            1 => {
                r = self.external.c.memory.get(self.external.c.mitem.line());
            }
            _ => {
                unreachable!();
            }
        }
        if self.external.c.memory.get(r) as i32 == b'\0' as i32 || (self.external.c.memory.get(r) as i32 == 10 || self.external.c.memory.get(r) as i32 == b'*' as i32 || self.external.c.memory.get(r) as i32 == b'#' as i32 || self.external.c.memory.get(r) as i32 == b';' as i32 || self.external.c.memory.get(r) as i32 == b'%' as i32) {
            self.external.c.memory.leave(frame);
            return;
        }
        fm = self.new_fm_entry();
        q = buf;
        while self.external.c.memory.get(r) as i32 != b' ' as i32 && self.external.c.memory.get(r) as i32 != b'<' as i32 && self.external.c.memory.get(r) as i32 != b'"' as i32 && self.external.c.memory.get(r) as i32 != b'\0' as i32 {
            if (q.since(buf) + 1) as u32 > 1024 {
                self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/mapfile.c").into(), (455_i32).into()]);
            }
            let old_2 = r;
            r = old_2.at(1);
            let old_3 = q;
            q = old_3.at(1);
            self.external.c.memory.set(old_3, self.external.c.memory.get(old_2));
        }
        self.external.c.memory.set(q, b'\0' as i8);
        if self.external.c.memory.get(r) as i32 == b' ' as i32 {
            r = r.at(1);
        }
        'bad_line: {
            'done: {
                if q > buf {
                    let value_2 = self.external.c.memory.xstrdup(buf);
                    self.external.c.memory.set(fm.tfm_name(), value_2);
                }
                if self.external.c.memory.get(r) as i32 == b'\0' as i32 {
                    break 'done;
                }
                if self.external.c.memory.get(fm.tfm_name()).is_null() {
                    let value_3 = self.external.c.memory.xstrdup(c!(b""));
                    self.external.c.memory.set(fm.tfm_name(), value_3);
                }
                if self.external.c.memory.isdigit(self.external.c.memory.get(r) as u8 as i32) == 0 {
                    q = buf;
                    while self.external.c.memory.get(r) as i32 != b' ' as i32 && self.external.c.memory.get(r) as i32 != b'<' as i32 && self.external.c.memory.get(r) as i32 != b'"' as i32 && self.external.c.memory.get(r) as i32 != b'\0' as i32 {
                        if (q.since(buf) + 1) as u32 > 1024 {
                            self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/mapfile.c").into(), (460_i32).into()]);
                        }
                        let old_4 = r;
                        r = old_4.at(1);
                        let old_5 = q;
                        q = old_5.at(1);
                        self.external.c.memory.set(old_5, self.external.c.memory.get(old_4));
                    }
                    self.external.c.memory.set(q, b'\0' as i8);
                    if self.external.c.memory.get(r) as i32 == b' ' as i32 {
                        r = r.at(1);
                    }
                    if q > buf {
                        let value_4 = self.external.c.memory.xstrdup(buf);
                        self.external.c.memory.set(fm.ps_name(), value_4);
                    }
                    if self.external.c.memory.get(r) as i32 == b'\0' as i32 {
                        break 'done;
                    }
                }
                if self.external.c.memory.isdigit(self.external.c.memory.get(r) as u8 as i32) != 0 {
                    s = r;
                    while self.external.c.memory.isdigit(self.external.c.memory.get(s) as u8 as i32) != 0 {
                        s = s.at(1);
                    }
                    if self.external.c.memory.get(s) as i32 == b' ' as i32 || self.external.c.memory.get(s) as i32 == b'"' as i32 || self.external.c.memory.get(s) as i32 == b'<' as i32 || self.external.c.memory.get(s) as i32 == b'\0' as i32 {
                        let value_5 = self.external.c.memory.atoi(r);
                        self.external.c.memory.set(fm.fd_flags(), value_5);
                        while self.external.c.memory.isdigit(self.external.c.memory.get(r) as u8 as i32) != 0 {
                            r = r.at(1);
                        }
                    }
                }
                loop {
                    if self.external.c.memory.get(r) as i32 == b' ' as i32 {
                        r = r.at(1);
                    }
                    'select: {
                        let entry = match self.external.c.memory.get(r) as i32 {
                            0 => 0,
                            34 => 1,
                            80 => 2,
                            _ => 3,
                        };
                        if entry <= 0 {
                            break 'done;
                        }
                        if entry <= 1 {
                            r = r.at(1);
                            v = 0;
                            u = v;
                            loop {
                                if self.external.c.memory.get(r) as i32 == b' ' as i32 {
                                    r = r.at(1);
                                }
                                if self.external.c.memory.sscanf(r, c!(b"%f %n"), &[d.into(), j.into()]) > 0 {
                                    s = r.at(self.external.c.memory.get(j));
                                    if self.external.c.memory.get(s.at(-1)) as i32 == b'E' as i32 || self.external.c.memory.get(s.at(-1)) as i32 == b'e' as i32 {
                                        s = s.at(-1);
                                    }
                                    let value_6 = self.external.c.memory.strlen(c!(b"SlantFont"));
                                    if self.external.c.memory.strncmp(s, c!(b"SlantFont"), value_6) == 0 {
                                        self.external.c.memory.set(d, (self.external.c.memory.get(d) as f64 * 1000.0) as f32);
                                        self.external.c.memory.set(fm.slant(), (if self.external.c.memory.get(d) > 0.0 { self.external.c.memory.get(d) as f64 + 0.5 } else { self.external.c.memory.get(d) as f64 - 0.5 }) as i32);
                                        let value_7 = self.external.c.memory.strlen(c!(b"SlantFont"));
                                        r = s.at(value_7);
                                    } else {
                                        let value_8 = self.external.c.memory.strlen(c!(b"ExtendFont"));
                                        if self.external.c.memory.strncmp(s, c!(b"ExtendFont"), value_8) == 0 {
                                            self.external.c.memory.set(d, (self.external.c.memory.get(d) as f64 * 1000.0) as f32);
                                            self.external.c.memory.set(fm.extend(), (if self.external.c.memory.get(d) > 0.0 { self.external.c.memory.get(d) as f64 + 0.5 } else { self.external.c.memory.get(d) as f64 - 0.5 }) as i32);
                                            if self.external.c.memory.get(fm.extend()) == 1000 {
                                                self.external.c.memory.set(fm.extend(), 0);
                                            }
                                            let value_9 = self.external.c.memory.strlen(c!(b"ExtendFont"));
                                            r = s.at(value_9);
                                        } else {
                                            r = s;
                                            while self.external.c.memory.get(r) as i32 != b' ' as i32 && self.external.c.memory.get(r) as i32 != b'"' as i32 && self.external.c.memory.get(r) as i32 != b'\0' as i32 {
                                                r = r.at(1);
                                            }
                                            self.external.c.memory.set(c, self.external.c.memory.get(r) as i32);
                                            self.external.c.memory.set(r, b'\0' as i8);
                                            self.pdftex_warn(c!(b"invalid entry for `%s': unknown name `%s' ignored"), &[self.external.c.memory.get(fm.tfm_name()).into(), s.into()]);
                                            self.external.c.memory.set(r, self.external.c.memory.get(c) as i8);
                                        }
                                    }
                                } else {
                                    while self.external.c.memory.get(r) as i32 != b' ' as i32 && self.external.c.memory.get(r) as i32 != b'"' as i32 && self.external.c.memory.get(r) as i32 != b'\0' as i32 {
                                        r = r.at(1);
                                    }
                                }
                                if self.external.c.memory.get(r) as i32 != b' ' as i32 {
                                    break;
                                }
                            }
                            if self.external.c.memory.get(r) as i32 == b'"' as i32 {
                                r = r.at(1);
                            } else {
                                self.pdftex_warn(c!(b"invalid entry for `%s': closing quote missing"), &[self.external.c.memory.get(fm.tfm_name()).into()]);
                                break 'bad_line;
                            }
                            break 'select;
                        }
                        if entry <= 2 {
                            if self.external.c.memory.sscanf(r, c!(b"PidEid=%i, %i %n"), &[a.into(), b.into(), c.into()]) >= 2 {
                                self.external.c.memory.set(fm.pid(), self.external.c.memory.get(a) as i16);
                                self.external.c.memory.set(fm.eid(), self.external.c.memory.get(b) as i16);
                                r = r.at(self.external.c.memory.get(c));
                                break 'select;
                            }
                        }
                        if entry <= 3 {
                            self.external.c.memory.set(b, 0);
                            self.external.c.memory.set(a, 0);
                            if self.external.c.memory.get(r) as i32 == b'<' as i32 {
                                let old_6 = r;
                                r = old_6.at(1);
                                self.external.c.memory.set(a, self.external.c.memory.get(old_6) as i32);
                                if self.external.c.memory.get(r) as i32 == b'<' as i32 || self.external.c.memory.get(r) as i32 == b'[' as i32 {
                                    let old_7 = r;
                                    r = old_7.at(1);
                                    self.external.c.memory.set(b, self.external.c.memory.get(old_7) as i32);
                                }
                            }
                            q = buf;
                            while self.external.c.memory.get(r) as i32 != b' ' as i32 && self.external.c.memory.get(r) as i32 != b'<' as i32 && self.external.c.memory.get(r) as i32 != b'"' as i32 && self.external.c.memory.get(r) as i32 != b'\0' as i32 {
                                if (q.since(buf) + 1) as u32 > 1024 {
                                    self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/mapfile.c").into(), (531_i32).into()]);
                                }
                                let old_8 = r;
                                r = old_8.at(1);
                                let old_9 = q;
                                q = old_9.at(1);
                                self.external.c.memory.set(old_9, self.external.c.memory.get(old_8));
                            }
                            self.external.c.memory.set(q, b'\0' as i8);
                            if self.external.c.memory.get(r) as i32 == b' ' as i32 {
                                r = r.at(1);
                            }
                            if self.external.c.memory.strlen(buf) > 4 && {
                                let value_10 = self.external.c.memory.index(buf, 0);
                                self.external.c.memory.strcasecmp(value_10.at(-4), c!(b".enc")) == 0
                            } {
                                let value_11 = self.add_encname(buf);
                                self.external.c.memory.set(fm.encname(), value_11);
                                v = 0;
                                u = v;
                            } else if self.external.c.memory.strlen(buf) > 0 {
                                if self.external.c.memory.get(a) == b'<' as i32 || u == b'<' as i32 {
                                    self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 1) as u16);
                                    if self.external.c.memory.get(a) == b'<' as i32 && self.external.c.memory.get(b) == 0 || self.external.c.memory.get(a) == 0 && v == 0 {
                                        self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 2) as u16);
                                    }
                                }
                                if q > buf {
                                    let value_12 = self.external.c.memory.xstrdup(buf);
                                    self.external.c.memory.set(fm.ff_name(), value_12);
                                }
                                if self.external.c.memory.get(r) as i32 == b'\0' as i32 {
                                    break 'done;
                                }
                                v = 0;
                                u = v;
                            } else {
                                u = self.external.c.memory.get(a);
                                v = self.external.c.memory.get(b);
                            }
                        }
                    }
                }
            }
            if !self.external.c.memory.get(fm.ps_name()).is_null() && self.check_std_t1font(self.external.c.memory.get(fm.ps_name())) >= 0 {
                self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 4) as u16);
            }
            if !self.external.c.memory.get(fm.ff_name()).is_null() && self.external.c.memory.strlen(self.external.c.memory.get(fm.ff_name())) > 3 {
                let value_13 = self.external.c.memory.index(self.external.c.memory.get(fm.ff_name()), 0);
                if self.external.c.memory.strcasecmp(value_13.at(-4), c!(b".ttf")) == 0 {
                    self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 32) as u16);
                } else {
                    let value_14 = self.external.c.memory.index(self.external.c.memory.get(fm.ff_name()), 0);
                    if self.external.c.memory.strcasecmp(value_14.at(-4), c!(b".ttc")) == 0 {
                        self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 32) as u16);
                    } else {
                        let value_15 = self.external.c.memory.index(self.external.c.memory.get(fm.ff_name()), 0);
                        if self.external.c.memory.strcasecmp(value_15.at(-4), c!(b".otf")) == 0 {
                            self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 64) as u16);
                        } else {
                            self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 16) as u16);
                        }
                    }
                }
            } else if self.external.c.memory.get(fm.ps_name()).is_null() {
                self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 128) as u16);
            } else {
                self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 16) as u16);
            }
            if self.check_fm_entry(fm, 1) != 0 {
                break 'bad_line;
            }
            if self.handle_subfont_fm(fm, self.external.c.memory.get(self.external.c.mitem.mode()) as i32) != 0 {
                self.external.c.memory.leave(frame);
                return;
            }
            if self.avl_do_entry(fm, self.external.c.memory.get(self.external.c.mitem.mode()) as i32) == 0 {
                self.external.c.memory.leave(frame);
                return;
            }
        }
        self.delete_fm_entry(fm);
        self.external.c.memory.leave(frame);
    }

    fn fm_read_info(&mut self) {
        if self.external.c.tfm_tree.is_null() {
            self.create_avl_trees();
        }
        if self.external.c.memory.get(self.external.c.mitem.line()).is_null() {
            return;
        }
        self.external.c.memory.set(self.external.c.mitem.lineno(), 1);
        match self.external.c.memory.get(self.external.c.mitem.type_()) {
            0 => {
                self.external.c.cur_file_name = self.external.c.memory.get(self.external.c.mitem.line());
                let value = self.maketexstring(self.external.c.cur_file_name);
                let value_2 = self.getnullstr();
                let value_3 = self.getnullstr();
                self.files.pack_file_name(StrNumber(value), StrNumber(value_2), StrNumber(value_3), &mut self.strings);
                if self.open_input(self.external.c.fm_file, 11, c!(b"rb")) == 0 {
                    self.pdftex_warn(c!(b"cannot open font map file"), &[]);
                } else {
                    let copy = self.name_of_file_copy();
                    self.external.c.cur_file_name = copy.at(1 - 1).cast();
                    self.tex_printf(c!(b"{%s"), &[self.external.c.cur_file_name.into()]);
                    while self.external.c.memory.feof(self.external.c.memory.get(self.external.c.fm_file)) == 0 {
                        self.fm_scan_line();
                        self.external.c.memory.set(self.external.c.mitem.lineno(), self.external.c.memory.get(self.external.c.mitem.lineno()) + 1);
                    }
                    self.external.c.memory.xfclose(self.external.c.memory.get(self.external.c.fm_file), self.external.c.cur_file_name);
                    self.tex_printf(c!(b"}"), &[]);
                    self.external.c.memory.set(self.external.c.fm_file, Ptr::null());
                }
            }
            1 => {
                self.external.c.cur_file_name = Ptr::null();
                self.fm_scan_line();
            }
            _ => {
                unreachable!();
            }
        }
        self.external.c.memory.set(self.external.c.mitem.line(), Ptr::null());
        self.external.c.cur_file_name = Ptr::null();
    }

    fn fmlookup(&mut self, f: i32) -> Ptr<i32> {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<FmEntry>(1);
        let mut tfm: Ptr<i8> = Ptr::null();
        let mut fm: Ptr<FmEntry> = Ptr::null();
        if self.external.c.tfm_tree.is_null() {
            self.fm_read_info();
        }
        tfm = self.makecstring(i32::from(self.fonts.font_name[f as usize]));
        assert!(self.external.c.memory.strcmp(tfm, self.external.c.nontfm) != 0);
        self.external.c.memory.set(tmp.tfm_name(), tfm);
        fm = self.avl_find(self.external.c.tfm_tree, tmp.cast::<Void>()).cast::<FmEntry>();
        if !fm.is_null() {
            self.external.c.memory.set(fm.in_use(), 1);
            let result = fm.cast::<i32>();
            self.external.c.memory.leave(frame);
            return result;
        }
        let result_2 = self.dummy_fm_entry().cast::<i32>();
        self.external.c.memory.leave(frame);
        result_2
    }

    pub(crate) fn c_hasfmentry(&mut self, f: i32) -> i32 {
        if Ptr::<i32>::to(self.pdf_fonts.pdf_font_map[f as usize] as u32).is_null() {
            self.pdf_fonts.pdf_font_map[f as usize] = self.fmlookup(f).number() as i32;
        }
        assert!(!Ptr::<i32>::to(self.pdf_fonts.pdf_font_map[f as usize] as u32).is_null());
        let value = Ptr::<i32>::to(self.pdf_fonts.pdf_font_map[f as usize] as u32);
        i32::from(value != self.dummy_fm_entry().cast::<i32>())
    }

    pub(crate) fn c_isscalable(&mut self, f: i32) -> i32 {
        i32::from(self.c_hasfmentry(f) != 0 && self.external.c.memory.get(Ptr::<i32>::to(self.pdf_fonts.pdf_font_map[f as usize] as u32).cast::<FmEntry>().type_()) as i32 & 128 == 0)
    }

    pub(crate) fn c_hasspacechar(&mut self, f: i32) -> i32 {
        let mut fm: Ptr<FmEntry> = Ptr::null();
        let mut fe: Ptr<FeEntry> = Ptr::null();
        if self.c_isscalable(f) == 0 {
            return 0;
        }
        fm = Ptr::<i32>::to(self.pdf_fonts.pdf_font_map[f as usize] as u32).cast::<FmEntry>();
        if !self.external.c.memory.get(fm.encname()).is_null() && {
            fe = self.get_fe_entry(self.external.c.memory.get(fm.encname()));
            !fe.is_null()
        } {
            let s: Ptr<i8> = self.external.c.memory.get(self.external.c.memory.get(fe.glyph_names()).at(32));
            assert!(!s.is_null());
            if self.external.c.memory.strcmp(s, c!(b"space")) == 0 {
                return 1;
            }
        }
        0
    }

    fn fm_valid_for_font_replacement(&mut self, fm: Ptr<FmEntry>) -> i32 {
        let mut ff: Ptr<FfEntry> = Ptr::null();
        assert!(!fm.is_null());
        assert!(!self.external.c.memory.get(fm.ff_name()).is_null());
        assert!(self.external.c.memory.get(fm.type_()) as i32 & 16 != 0);
        ff = self.check_ff_exist(self.external.c.memory.get(fm.ff_name()), 0);
        assert!(!ff.is_null());
        if self.external.c.memory.get(ff.ff_path()).is_null() {
            return 0;
        }
        1
    }

    pub(crate) fn lookup_fontmap(&mut self, ps_name: Ptr<i8>) -> Ptr<FmEntry> {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<FmEntry>(1);
        let e = self.external.c.memory.local::<Ptr<i8>>(1);
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let t2 = self.external.c.memory.local::<AvlTraverser>(1);
        let mut fm: Ptr<FmEntry> = Ptr::null();
        let mut fm2: Ptr<FmEntry> = Ptr::null();
        let mut a: Ptr<i8> = Ptr::null();
        let mut b: Ptr<i8> = Ptr::null();
        let mut c: Ptr<i8> = Ptr::null();
        let mut d: Ptr<i8> = Ptr::null();
        let mut s: Ptr<i8> = Ptr::null();
        let mut i: i32 = 0;
        let mut sl: i32 = 0;
        let mut ex: i32 = 0;
        if self.external.c.tfm_tree.is_null() {
            self.fm_read_info();
        }
        assert!(!ps_name.is_null());
        s = ps_name;
        if self.external.c.memory.strlen(ps_name) > 7 {
            i = 0;
            'repeat: while i < 6 {
                if (self.external.c.memory.get(s) as i32) < b'A' as i32 || self.external.c.memory.get(s) as i32 > b'Z' as i32 {
                    break 'repeat;
                }
                i += 1;
                s = s.at(1);
            }
            if i == 6 && self.external.c.memory.get(s) as i32 == b'+' as i32 {
                s = s.at(1);
            } else {
                s = ps_name;
            }
        }
        self.external.c.memory.set(tmp.slant(), 0);
        self.external.c.memory.set(tmp.extend(), 0);
        a = self.external.c.memory.strstr(s, c!(b"-Slant_"));
        if !a.is_null() {
            let value = self.external.c.memory.strlen(c!(b"-Slant_"));
            b = a.at(value);
            sl = self.external.c.memory.strtol(b, e, 10) as i32;
            if self.external.c.memory.get(e) != b && {
                let value_2 = self.external.c.memory.get(e);
                value_2 == self.external.c.memory.index(b, 0)
            } {
                self.external.c.memory.set(tmp.slant(), sl);
                self.external.c.memory.set(a, b'\0' as i8);
            } else if self.external.c.memory.get(e) != b {
                c = self.external.c.memory.strstr(self.external.c.memory.get(e), c!(b"-Extend_"));
                if !c.is_null() {
                    let value_3 = self.external.c.memory.strlen(c!(b"-Extend_"));
                    d = c.at(value_3);
                    ex = self.external.c.memory.strtol(d, e, 10) as i32;
                    if self.external.c.memory.get(e) != d && {
                        let value_4 = self.external.c.memory.get(e);
                        value_4 == self.external.c.memory.index(d, 0)
                    } {
                        self.external.c.memory.set(tmp.slant(), sl);
                        self.external.c.memory.set(tmp.extend(), ex);
                        self.external.c.memory.set(a, b'\0' as i8);
                    }
                }
            }
        } else {
            a = self.external.c.memory.strstr(s, c!(b"-Extend_"));
            if !a.is_null() {
                let value_5 = self.external.c.memory.strlen(c!(b"-Extend_"));
                b = a.at(value_5);
                ex = self.external.c.memory.strtol(b, e, 10) as i32;
                if self.external.c.memory.get(e) != b && {
                    let value_6 = self.external.c.memory.get(e);
                    value_6 == self.external.c.memory.index(b, 0)
                } {
                    self.external.c.memory.set(tmp.extend(), ex);
                    self.external.c.memory.set(a, b'\0' as i8);
                }
            }
        }
        self.external.c.memory.set(tmp.ps_name(), s);
        fm = self.avl_t_find(t, self.external.c.ps_tree, tmp.cast::<Void>()).cast::<FmEntry>();
        if fm.is_null() {
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        self.external.c.memory.copy(t2, t);
        fm2 = self.avl_t_prev(t2).cast::<FmEntry>();
        loop {
            if self.fm_valid_for_font_replacement(fm) != 0 {
                let result_2 = fm;
                self.external.c.memory.leave(frame);
                return result_2;
            }
            fm = self.avl_t_next(t).cast::<FmEntry>();
            if !(!fm.is_null() && self.comp_fm_entry_ps(fm.cast::<Void>(), tmp.cast::<Void>(), Ptr::null()) == 0) {
                break;
            }
        }
        while !fm2.is_null() && self.comp_fm_entry_ps(fm2.cast::<Void>(), tmp.cast::<Void>(), Ptr::null()) == 0 {
            if self.fm_valid_for_font_replacement(fm2) != 0 {
                let result_3 = fm2;
                self.external.c.memory.leave(frame);
                return result_3;
            }
            fm2 = self.avl_t_prev(t2).cast::<FmEntry>();
        }
        let result_4 = Ptr::null();
        self.external.c.memory.leave(frame);
        result_4
    }

    fn process_map_item(&mut self, mut s: Ptr<i8>, type_: i32) {
        let mut p: Ptr<i8> = Ptr::null();
        let mut mode: i32 = 0;
        if self.external.c.memory.get(s) as i32 == b' ' as i32 {
            s = s.at(1);
        }
        match self.external.c.memory.get(s) as u8 {
            b'+' => {
                mode = 0;
                s = s.at(1);
            }
            b'=' => {
                mode = 1;
                s = s.at(1);
            }
            b'-' => {
                mode = 2;
                s = s.at(1);
            }
            _ => {
                mode = 0;
                self.external.c.memory.set(self.external.c.mitem.line(), Ptr::null());
            }
        }
        if self.external.c.memory.get(s) as i32 == b' ' as i32 {
            s = s.at(1);
        }
        p = s;
        match type_ {
            0 => {
                while self.external.c.memory.get(p) as i32 != b'\0' as i32 && self.external.c.memory.get(p) as i32 != b' ' as i32 {
                    p = p.at(1);
                }
                self.external.c.memory.set(p, b'\0' as i8);
            }
            1 => {

            }
            _ => {
                unreachable!();
            }
        }
        if !self.external.c.memory.get(self.external.c.mitem.line()).is_null() {
            self.fm_read_info();
        }
        if self.external.c.memory.get(s) as i32 != b'\0' as i32 {
            self.external.c.memory.set(self.external.c.mitem.mode(), mode as u32);
            self.external.c.memory.set(self.external.c.mitem.type_(), type_ as u32);
            self.external.c.memory.set(self.external.c.mitem.line(), s);
            self.fm_read_info();
        }
    }

    pub(crate) fn c_pdfmapfile(&mut self, t: i32) {
        let value = across(self.tokens_to_string(Pointer(t))).0;
        let value_2 = self.makecstring(value);
        self.process_map_item(value_2, 0);
        self.strings.flush_str(StrNumber(self.pdf_fonts.last_tokens_string.0));
    }

    pub(crate) fn c_pdfmapline(&mut self, t: i32) {
        let value = across(self.tokens_to_string(Pointer(t))).0;
        let value_2 = self.makecstring(value);
        self.process_map_item(value_2, 1);
        self.strings.flush_str(StrNumber(self.pdf_fonts.last_tokens_string.0));
    }

    pub(crate) fn c_pdfmaplinesp(&mut self) {
        self.process_map_item(c!(b"=pdftexspace PdfTeX-Space <pdftexspace.pfb"), 1);
    }

    pub(crate) fn pdfinitmapfile(&mut self, map_name: Ptr<i8>) {
        assert!(self.external.c.mitem.is_null());
        self.external.c.mitem = self.external.c.memory.xmalloc(24).cast::<Mitem>();
        self.external.c.memory.set(self.external.c.mitem.mode(), 0);
        self.external.c.memory.set(self.external.c.mitem.type_(), 0);
        let value = self.external.c.memory.xstrdup(map_name);
        self.external.c.memory.set(self.external.c.mitem.line(), value);
    }

    pub(crate) fn check_ff_exist(&mut self, ff_name: Ptr<i8>, is_tt: i32) -> Ptr<FfEntry> {
        let frame = self.external.c.memory.enter();
        let tmp = self.external.c.memory.local::<FfEntry>(1);
        let mut ff: Ptr<FfEntry> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        assert!(!ff_name.is_null());
        self.external.c.memory.set(tmp.ff_name(), ff_name);
        ff = self.avl_find(self.external.c.ff_tree, tmp.cast::<Void>()).cast::<FfEntry>();
        if ff.is_null() {
            ff = self.new_ff_entry();
            let value = self.external.c.memory.xstrdup(ff_name);
            self.external.c.memory.set(ff.ff_name(), value);
            if is_tt != 0 {
                let value_2 = self.kpse_find_file(ff_name, 36, 0);
                self.external.c.memory.set(ff.ff_path(), value_2);
            } else {
                let value_3 = self.kpse_find_file(ff_name, 32, 0);
                self.external.c.memory.set(ff.ff_path(), value_3);
            }
            aa = self.avl_probe(self.external.c.ff_tree, ff.cast::<Void>());
            assert!(!aa.is_null());
        }
        let result = ff;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn destroy_fm_entry_tfm(&mut self, pa: Ptr<Void>, pb: Ptr<Void>) {
        let mut fm: Ptr<FmEntry> = Ptr::null();
        fm = pa.cast::<FmEntry>();
        if self.external.c.memory.get(fm.links()) as i32 & 2 == 0 {
            self.delete_fm_entry(fm);
        } else {
            self.external.c.memory.set(fm.links(), (self.external.c.memory.get(fm.links()) as i32 & -2) as u16);
        }
    }

    pub(crate) fn destroy_fm_entry_ps(&mut self, pa: Ptr<Void>, pb: Ptr<Void>) {
        let mut fm: Ptr<FmEntry> = Ptr::null();
        fm = pa.cast::<FmEntry>();
        if self.external.c.memory.get(fm.links()) as i32 & 1 == 0 {
            self.delete_fm_entry(fm);
        } else {
            self.external.c.memory.set(fm.links(), (self.external.c.memory.get(fm.links()) as i32 & -3) as u16);
        }
    }

    pub(crate) fn destroy_ff_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>) {
        let mut ff: Ptr<FfEntry> = Ptr::null();
        ff = pa.cast::<FfEntry>();
        self.delete_ff_entry(ff);
    }

    pub(crate) fn fm_free(&mut self) {
        if !self.external.c.tfm_tree.is_null() {
            self.avl_destroy(self.external.c.tfm_tree, DESTROY_FM_ENTRY_TFM);
            self.external.c.tfm_tree = Ptr::null();
        }
        if !self.external.c.ps_tree.is_null() {
            self.avl_destroy(self.external.c.ps_tree, DESTROY_FM_ENTRY_PS);
            self.external.c.ps_tree = Ptr::null();
        }
        if !self.external.c.ff_tree.is_null() {
            self.avl_destroy(self.external.c.ff_tree, DESTROY_FF_ENTRY);
            self.external.c.ff_tree = Ptr::null();
        }
    }
}
