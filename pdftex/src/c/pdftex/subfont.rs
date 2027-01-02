//! From `subfont`.

use crate::Tex;
use crate::strings::StrNumber;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn new_subfont_entry(&mut self) -> Ptr<SubfontEntry> {
        let mut i: i32 = 0;
        let mut subfont: Ptr<SubfontEntry> = Ptr::null();
        subfont = self.external.c.memory.xmalloc(2064).cast::<SubfontEntry>();
        self.external.c.memory.set(subfont.infix(), Ptr::null());
        i = 0;
        while i < 256 {
            self.external.c.memory.set(subfont.charcodes().at(i), -1);
            i += 1;
        }
        self.external.c.memory.set(subfont.next(), Ptr::null());
        subfont
    }

    fn new_sfd_entry(&mut self) -> Ptr<SfdEntry> {
        let mut sfd: Ptr<SfdEntry> = Ptr::null();
        sfd = self.external.c.memory.xmalloc(16).cast::<SfdEntry>();
        self.external.c.memory.set(sfd.name(), Ptr::null());
        self.external.c.memory.set(sfd.subfont(), Ptr::null());
        sfd
    }

    pub(crate) fn destroy_sfd_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>) {
        let mut p: Ptr<SubfontEntry> = Ptr::null();
        let mut q: Ptr<SubfontEntry> = Ptr::null();
        let mut sfd: Ptr<SfdEntry> = Ptr::null();
        sfd = pa.cast::<SfdEntry>();
        p = self.external.c.memory.get(sfd.subfont());
        while !p.is_null() {
            q = self.external.c.memory.get(p.next());
            if !self.external.c.memory.get(p.infix()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(p.infix()).cast::<Void>());
            }
            self.external.c.memory.set(p.infix(), Ptr::null());
            if !p.is_null() {
                self.external.c.memory.free(p.cast::<Void>());
            }
            p = Ptr::null();
            p = q;
        }
        if !self.external.c.memory.get(sfd.name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(sfd.name()).cast::<Void>());
        }
        self.external.c.memory.set(sfd.name(), Ptr::null());
    }

    pub(crate) fn comp_sfd_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(self.external.c.memory.get(pa.cast::<SfdEntry>().name()), self.external.c.memory.get(pb.cast::<SfdEntry>().name()))
    }

    pub(crate) fn sfd_free(&mut self) {
        if !self.external.c.sfd_tree.is_null() {
            self.avl_destroy(self.external.c.sfd_tree, DESTROY_SFD_ENTRY);
        }
    }

    fn sfd_getline(&mut self, expect_eof: i32) {
        let mut p: Ptr<i8> = Ptr::null();
        let mut c: i32 = 0;
        'restart: loop {
            if self.external.c.memory.feof(self.external.c.memory.get(self.external.c.sfd_file)) != 0 {
                if expect_eof != 0 {
                    return;
                } else {
                    self.pdftex_fail(c!(b"unexpected end of file"), &[]);
                }
            }
            p = self.external.c.sfd_line;
            loop {
                c = self.external.c.memory.getc(self.external.c.memory.get(self.external.c.sfd_file));
                if c == 9 {
                    c = 32;
                }
                if c == 13 || c == -1 {
                    c = 10;
                }
                if c != b' ' as i32 || p > self.external.c.sfd_line && self.external.c.memory.get(p.at(-1)) as i32 != 32 {
                    if (p.since(self.external.c.sfd_line) + 1) as u32 > 256 {
                        self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/subfont.c").into(), (95_i32).into()]);
                    }
                    let old = p;
                    p = old.at(1);
                    self.external.c.memory.set(old, c as i8);
                }
                if c == 10 {
                    break;
                }
            }
            if (p.since(self.external.c.sfd_line) + 2) as u32 > 256 {
                self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/subfont.c").into(), (97_i32).into()]);
            }
            if p.since(self.external.c.sfd_line) > 1 && self.external.c.memory.get(p.at(-1)) as i32 != 10 {
                let old_2 = p;
                p = old_2.at(1);
                self.external.c.memory.set(old_2, 10);
            }
            if p.since(self.external.c.sfd_line) > 2 && self.external.c.memory.get(p.at(-2)) as i32 == 32 {
                self.external.c.memory.set(p.at(-2), 10);
                p = p.at(-1);
            }
            self.external.c.memory.set(p, 0);
            if p.since(self.external.c.sfd_line) < 2 || self.external.c.memory.get(self.external.c.sfd_line) as i32 == b'#' as i32 {
                continue 'restart;
            }
            break 'restart;
        }
    }

    fn read_sfd(&mut self, sfd_name: Ptr<i8>) -> Ptr<SfdEntry> {
        let frame = self.external.c.memory.enter();
        let tmp_sfd = self.external.c.memory.local::<SfdEntry>(1);
        let buf = self.external.c.memory.local::<i8>(256);
        let i = self.external.c.memory.local::<i64>(1);
        let j = self.external.c.memory.local::<i64>(1);
        let n = self.external.c.memory.local::<i32>(1);
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        let mut sfd: Ptr<SfdEntry> = Ptr::null();
        let mut sf: Ptr<SubfontEntry> = Ptr::null();
        let mut p: Ptr<i8> = Ptr::null();
        let mut k: i64 = 0;
        self.external.c.memory.set(tmp_sfd.name(), sfd_name);
        if self.external.c.sfd_tree.is_null() {
            self.external.c.sfd_tree = self.avl_create(COMP_SFD_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.sfd_tree.is_null());
        }
        sfd = self.avl_find(self.external.c.sfd_tree, tmp_sfd.cast::<Void>()).cast::<SfdEntry>();
        if !sfd.is_null() {
            let result = sfd;
            self.external.c.memory.leave(frame);
            return result;
        }
        self.external.c.cur_file_name = sfd_name;
        let value = self.maketexstring(self.external.c.cur_file_name);
        let value_2 = self.getnullstr();
        let value_3 = self.getnullstr();
        self.files.pack_file_name(StrNumber(value), StrNumber(value_2), StrNumber(value_3), &mut self.strings);
        if self.open_input(self.external.c.sfd_file, 46, c!(b"rb")) == 0 {
            self.pdftex_warn(c!(b"cannot open SFD file for reading"), &[]);
            self.external.c.cur_file_name = Ptr::null();
            let result_2 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_2;
        }
        self.tex_printf(c!(b"{"), &[]);
        self.tex_printf(c!(b"%s"), &[self.external.c.cur_file_name.into()]);
        sfd = self.new_sfd_entry();
        let value_4 = self.external.c.memory.xstrdup(sfd_name);
        self.external.c.memory.set(sfd.name(), value_4);
        while self.external.c.memory.feof(self.external.c.memory.get(self.external.c.sfd_file)) == 0 {
            self.sfd_getline(1);
            if self.external.c.memory.get(self.external.c.sfd_line) as i32 == 10 {
                break;
            }
            sf = self.new_subfont_entry();
            self.external.c.memory.set(sf.next(), self.external.c.memory.get(sfd.subfont()));
            self.external.c.memory.set(sfd.subfont(), sf);
            self.external.c.memory.sscanf(self.external.c.sfd_line, c!(b"%s %n"), &[buf.into(), n.into()]);
            let value_5 = self.external.c.memory.xstrdup(buf);
            self.external.c.memory.set(sf.infix(), value_5);
            p = self.external.c.sfd_line.at(self.external.c.memory.get(n));
            k = 0;
            'read_ranges: loop {
                loop {
                    if self.external.c.memory.get(p) as i32 == b'\\' as i32 {
                        self.sfd_getline(0);
                        p = self.external.c.sfd_line;
                        continue 'read_ranges;
                    } else if self.external.c.memory.get(p) as i32 == 0 {
                        break;
                    }
                    if self.external.c.memory.sscanf(p, c!(b" %li %n"), &[i.into(), n.into()]) == 0 {
                        self.pdftex_fail(c!(b"invalid token:\n%s"), &[p.into()]);
                    }
                    p = p.at(self.external.c.memory.get(n));
                    if self.external.c.memory.get(p) as i32 == b':' as i32 {
                        k = self.external.c.memory.get(i);
                        p = p.at(1);
                    } else if self.external.c.memory.get(p) as i32 == b'_' as i32 {
                        if self.external.c.memory.sscanf(p.at(1), c!(b" %li %n"), &[j.into(), n.into()]) == 0 {
                            self.pdftex_fail(c!(b"invalid token:\n%s"), &[p.into()]);
                        }
                        if self.external.c.memory.get(i) > self.external.c.memory.get(j) || k + (self.external.c.memory.get(j) - self.external.c.memory.get(i)) > 255 {
                            self.pdftex_fail(c!(b"invalid range:\n%s"), &[p.into()]);
                        }
                        while self.external.c.memory.get(i) <= self.external.c.memory.get(j) {
                            let old = self.external.c.memory.get(i);
                            self.external.c.memory.set(i, old + 1);
                            let old_2 = k;
                            k += 1;
                            self.external.c.memory.set(sf.charcodes().at(old_2), old);
                        }
                        p = p.at(self.external.c.memory.get(n) + 1);
                    } else {
                        let old_3 = k;
                        k += 1;
                        self.external.c.memory.set(sf.charcodes().at(old_3), self.external.c.memory.get(i));
                    }
                }
                break 'read_ranges;
            }
        }
        self.external.c.memory.xfclose(self.external.c.memory.get(self.external.c.sfd_file), self.external.c.cur_file_name);
        self.tex_printf(c!(b"}"), &[]);
        aa = self.avl_probe(self.external.c.sfd_tree, sfd.cast::<Void>());
        assert!(!aa.is_null());
        let result_3 = sfd;
        self.external.c.memory.leave(frame);
        result_3
    }

    pub(crate) fn handle_subfont_fm(&mut self, fm: Ptr<FmEntry>, mode: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        let mut l: u64 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        let mut q: Ptr<i8> = Ptr::null();
        let mut r: Ptr<i8> = Ptr::null();
        let mut sfd: Ptr<SfdEntry> = Ptr::null();
        let mut sf: Ptr<SubfontEntry> = Ptr::null();
        let mut fm2: Ptr<FmEntry> = Ptr::null();
        assert!(!self.external.c.memory.get(fm.tfm_name()).is_null());
        p = self.external.c.memory.get(fm.tfm_name());
        q = self.external.c.memory.index(p, b'@' as i32);
        if q.is_null() {
            self.external.c.memory.leave(frame);
            return 0;
        }
        r = self.external.c.memory.index(q.at(1), b'@' as i32);
        if r.is_null() {
            self.external.c.memory.leave(frame);
            return 0;
        }
        if q <= p || r <= q.at(1) || r.since(p) as u64 != self.external.c.memory.strlen(p).wrapping_sub(1) {
            self.external.c.memory.leave(frame);
            return 0;
        }
        l = r.since(q.at(1)) as u64;
        self.external.c.memory.strncpy(buf, q.at(1), l);
        self.external.c.memory.set(buf.at(l), 0);
        if self.external.c.memory.strlen(buf).wrapping_add(4) as u32 > 256 {
            self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/subfont.c").into(), (196_i32).into()]);
        }
        self.external.c.memory.strcat(buf, c!(b".sfd"));
        sfd = self.read_sfd(buf);
        if sfd.is_null() {
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.external.c.memory.set(fm.type_(), (self.external.c.memory.get(fm.type_()) as i32 | 8) as u16);
        if !self.external.c.memory.get(fm.ps_name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(fm.ps_name()).cast::<Void>());
        }
        self.external.c.memory.set(fm.ps_name(), Ptr::null());
        self.external.c.memory.set(fm.ps_name(), Ptr::null());
        if self.external.c.memory.get(fm.pid()) as i32 == -1 {
            self.external.c.memory.set(fm.pid(), 3);
            self.external.c.memory.set(fm.eid(), 1);
        }
        l = q.since(p) as u64;
        sf = self.external.c.memory.get(sfd.subfont());
        while !sf.is_null() {
            self.external.c.memory.strncpy(buf, p, l);
            self.external.c.memory.set(buf.at(l), 0);
            self.external.c.memory.strcat(buf, self.external.c.memory.get(sf.infix()));
            fm2 = self.new_fm_entry();
            let value = self.external.c.memory.xstrdup(buf);
            self.external.c.memory.set(fm2.tfm_name(), value);
            let value_2 = self.external.c.memory.xstrdup(self.external.c.memory.get(fm.ff_name()));
            self.external.c.memory.set(fm2.ff_name(), value_2);
            self.external.c.memory.set(fm2.type_(), self.external.c.memory.get(fm.type_()));
            self.external.c.memory.set(fm2.pid(), self.external.c.memory.get(fm.pid()));
            self.external.c.memory.set(fm2.eid(), self.external.c.memory.get(fm.eid()));
            self.external.c.memory.set(fm2.subfont(), sf);
            if self.avl_do_entry(fm2, mode) != 0 {
                self.delete_fm_entry(fm2);
            }
            sf = self.external.c.memory.get(sf.next());
        }
        self.delete_fm_entry(fm);
        self.external.c.memory.leave(frame);
        1
    }
}
