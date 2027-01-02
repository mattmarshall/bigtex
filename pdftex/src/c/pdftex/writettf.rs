//! From `writettf`.

use crate::Tex;
use crate::strings::StrNumber;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    fn new_ttf_cmap_entry(&mut self) -> Ptr<TtfCmapEntry> {
        let mut e: Ptr<TtfCmapEntry> = Ptr::null();
        e = self.external.c.memory.xmalloc(24).cast::<TtfCmapEntry>();
        self.external.c.memory.set(e.ttf_name(), Ptr::null());
        self.external.c.memory.set(e.table(), Ptr::null());
        e
    }

    pub(crate) fn destroy_ttf_cmap_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>) {
        let mut p: Ptr<TtfCmapEntry> = Ptr::null();
        p = pa.cast::<TtfCmapEntry>();
        if !self.external.c.memory.get(p.ttf_name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(p.ttf_name()).cast::<Void>());
        }
        self.external.c.memory.set(p.ttf_name(), Ptr::null());
        if !self.external.c.memory.get(p.table()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(p.table()).cast::<Void>());
        }
        self.external.c.memory.set(p.table(), Ptr::null());
        if !p.is_null() {
            self.external.c.memory.free(p.cast::<Void>());
        }
        p = Ptr::null();
    }

    pub(crate) fn ttf_free(&mut self) {
        if !self.external.c.ttf_cmap_tree.is_null() {
            self.avl_destroy(self.external.c.ttf_cmap_tree, DESTROY_TTF_CMAP_ENTRY);
        }
    }

    pub(crate) fn comp_ttf_cmap_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        let p1: Ptr<TtfCmapEntry> = pa.cast::<TtfCmapEntry>();
        let p2: Ptr<TtfCmapEntry> = pb.cast::<TtfCmapEntry>();
        let mut i: i32 = 0;
        assert!(!self.external.c.memory.get(p1.ttf_name()).is_null() && !self.external.c.memory.get(p2.ttf_name()).is_null());
        i = self.external.c.memory.strcmp(self.external.c.memory.get(p1.ttf_name()), self.external.c.memory.get(p2.ttf_name()));
        if i != 0 {
            return i;
        }
        if self.external.c.memory.get(p1.pid()) as i32 > self.external.c.memory.get(p2.pid()) as i32 {
            return 1;
        }
        if (self.external.c.memory.get(p1.pid()) as i32) < self.external.c.memory.get(p2.pid()) as i32 {
            return -1;
        }
        if self.external.c.memory.get(p1.eid()) as i32 > self.external.c.memory.get(p2.eid()) as i32 {
            return 1;
        }
        if (self.external.c.memory.get(p1.eid()) as i32) < self.external.c.memory.get(p2.eid()) as i32 {
            return -1;
        }
        0
    }

    fn ttf_addchksm(&mut self, b: u8) -> u8 {
        self.external.c.tmp_ulong = (self.external.c.tmp_ulong << 8).wrapping_add(b as u32);
        self.external.c.tab_length = self.external.c.tab_length.wrapping_add(1);
        if self.external.c.tab_length % 4 == 0 {
            self.external.c.checksum = self.external.c.checksum.wrapping_add(self.external.c.tmp_ulong);
            self.external.c.tmp_ulong = 0;
        }
        b
    }

    fn ttf_getchksm(&mut self) -> u32 {
        while self.external.c.tab_length % 4 != 0 {
            let value = self.ttf_addchksm(0);
            self.fb_putchar(value);
        }
        self.external.c.checksum
    }

    fn ttf_putnum(&mut self, mut s: i32, n: i64) -> i64 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(5);
        let mut i: i64 = n;
        let mut p: Ptr<i8> = buf;
        while {
            let old = s;
            s -= 1;
            old > 0
        } {
            let old_2 = p;
            p = old_2.at(1);
            self.external.c.memory.set(old_2, (i & 255) as i8);
            i >>= 8;
        }
        p = p.at(-1);
        while p >= buf {
            let old_3 = p;
            p = old_3.at(-1);
            let value = self.ttf_addchksm(self.external.c.memory.get(old_3) as u8);
            self.fb_putchar(value);
        }
        let result = n;
        self.external.c.memory.leave(frame);
        result
    }

    fn ttf_getnum(&mut self, mut s: i32) -> i64 {
        let mut i: i64 = 0;
        let mut c: i32 = 0;
        while s > 0 {
            c = self.xgetc(self.external.c.memory.get(self.external.c.ttf_file));
            if c < 0 {
                self.pdftex_fail(c!(b"unexpected EOF"), &[]);
            }
            i = (i << 8) + c as i64;
            s -= 1;
        }
        i
    }

    fn ttf_funit(&mut self, n: i64) -> i64 {
        if n < 0 {
            return -(-n / self.external.c.upem as i64 * 1000 + -n % self.external.c.upem as i64 * 1000 / self.external.c.upem as i64);
        } else {
            return n / self.external.c.upem as i64 * 1000 + n % self.external.c.upem as i64 * 1000 / self.external.c.upem as i64;
        }
    }

    fn ttf_ncopy(&mut self, mut n: i32) {
        while {
            let old = n;
            n -= 1;
            old > 0
        } {
            let value = self.ttf_getnum(1) as u8 as i64;
            self.ttf_putnum(1, value) as u8;
        }
    }

    fn ttf_name_lookup(&mut self, s: Ptr<i8>, required: i32) -> Ptr<DirtabEntry> {
        let mut tab: Ptr<DirtabEntry> = Ptr::null();
        tab = self.external.c.dir_tab;
        'repeat: while tab.since(self.external.c.dir_tab) < self.external.c.ntabs as i64 {
            if self.external.c.memory.strncmp(tab.tag(), s, 4) == 0 {
                break 'repeat;
            }
            tab = tab.at(1);
        }
        if tab.since(self.external.c.dir_tab) == self.external.c.ntabs as i64 {
            if required != 0 {
                self.pdftex_fail(c!(b"can't find table `%s'"), &[s.into()]);
            } else {
                tab = Ptr::null();
            }
        }
        tab
    }

    fn ttf_seek_tab(&mut self, name: Ptr<i8>, offset: i32) -> Ptr<DirtabEntry> {
        let tab: Ptr<DirtabEntry> = self.ttf_name_lookup(name, 1);
        self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.ttf_file), self.external.c.memory.get(tab.offset()).wrapping_add(offset as u32) as i64, 0, self.external.c.cur_file_name);
        tab
    }

    fn ttf_seek_off(&mut self, offset: i32) {
        self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.ttf_file), offset as i64, 0, self.external.c.cur_file_name);
    }

    fn ttf_copy_encoding(&mut self) {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut i: i32 = 0;
        let mut q: Ptr<i32> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        let mut glyph_names: Ptr<Ptr<i8>> = Ptr::null();
        let mut charcodes: Ptr<i64> = Ptr::null();
        let mut e: Ptr<TtfencEntry> = self.external.c.ttfenc_tab;
        assert!(!self.external.c.memory.get(self.external.c.writettf_fd_cur.tx_tree()).is_null());
        if !self.external.c.memory.get(self.external.c.writettf_fd_cur.fe()).is_null() {
            glyph_names = self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fe()).glyph_names());
            assert!(!glyph_names.is_null());
            i = 0;
            while i < 256 {
                self.external.c.memory.set(self.external.c.ttfenc_tab.at(i).name(), self.external.c.notdef);
                i += 1;
            }
            if self.external.c.memory.strcmp(self.external.c.memory.get(glyph_names.at(97)), c!(b"a")) == 0 {
                q = self.external.c.memory.xmalloc(4).cast::<i32>();
                self.external.c.memory.set(q, b'a' as i32);
                aa = self.avl_probe(self.external.c.memory.get(self.external.c.writettf_fd_cur.tx_tree()), q.cast::<Void>());
                assert!(!aa.is_null());
            }
            self.avl_t_init(t, self.external.c.memory.get(self.external.c.writettf_fd_cur.tx_tree()));
            q = self.avl_t_first(t, self.external.c.memory.get(self.external.c.writettf_fd_cur.tx_tree())).cast::<i32>();
            while !q.is_null() {
                assert!(self.external.c.memory.get(q) >= 0 && self.external.c.memory.get(q) < 256);
                self.external.c.memory.set(self.external.c.ttfenc_tab.at(self.external.c.memory.get(q)).name(), self.external.c.memory.get(glyph_names.at(self.external.c.memory.get(q))));
                q = self.avl_t_next(t).cast::<i32>();
            }
            self.make_subset_tag(self.external.c.writettf_fd_cur);
        } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 8 != 0 {
            charcodes = self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).subfont()).charcodes();
            assert!(!charcodes.is_null());
            i = 0;
            while i < 256 {
                self.external.c.memory.set(self.external.c.ttfenc_tab.at(i).code(), -1);
                i += 1;
            }
            self.avl_t_init(t, self.external.c.memory.get(self.external.c.writettf_fd_cur.tx_tree()));
            q = self.avl_t_first(t, self.external.c.memory.get(self.external.c.writettf_fd_cur.tx_tree())).cast::<i32>();
            while !q.is_null() {
                assert!(self.external.c.memory.get(q) >= 0 && self.external.c.memory.get(q) < 256);
                e = self.external.c.ttfenc_tab.at(self.external.c.memory.get(q));
                self.external.c.memory.set(e.code(), self.external.c.memory.get(charcodes.at(self.external.c.memory.get(q))));
                if self.external.c.memory.get(e.code()) == -1 {
                    self.pdftex_warn(c!(b"character %i in subfont %s is not mapped to any charcode"), &[self.external.c.memory.get(q).into(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).tfm_name()).into()]);
                } else {
                    assert!(self.external.c.memory.get(e.code()) < 65536);
                    self.external.c.memory.sprintf(self.external.c.ttf_copy_encoding_buf, c!(b"/c%4.4X"), &[(self.external.c.memory.get(e.code()) as i32).into()]);
                    let value = self.external.c.memory.xstrdup(self.external.c.ttf_copy_encoding_buf).cast::<Void>();
                    aa = self.avl_probe(self.external.c.memory.get(self.external.c.writettf_fd_cur.gl_tree()), value);
                    assert!(!aa.is_null());
                }
                q = self.avl_t_next(t).cast::<i32>();
            }
            self.make_subset_tag(self.external.c.writettf_fd_cur);
        } else {
            unreachable!();
        }
        self.external.c.memory.leave(frame);
    }

    fn strip_spaces_and_delims(&mut self, mut s: Ptr<i8>, l: i32) -> Ptr<i8> {
        let mut p: Ptr<i8> = self.external.c.strip_spaces_and_delims_buf;
        let mut i: i32 = 0;
        assert!(l >= 0 && l < 256);
        i = 0;
        while i < l {
            'step: {
                if self.external.c.memory.get(s) as i32 == b'(' as i32 || self.external.c.memory.get(s) as i32 == b')' as i32 || self.external.c.memory.get(s) as i32 == b'<' as i32 || self.external.c.memory.get(s) as i32 == b'>' as i32 || self.external.c.memory.get(s) as i32 == b'[' as i32 || self.external.c.memory.get(s) as i32 == b']' as i32 || self.external.c.memory.get(s) as i32 == b'{' as i32 || self.external.c.memory.get(s) as i32 == b'}' as i32 || self.external.c.memory.get(s) as i32 == b'/' as i32 || self.external.c.memory.get(s) as i32 == b'%' as i32 || self.external.c.memory.isspace(self.external.c.memory.get(s) as u8 as i32) != 0 {
                    break 'step;
                }
                let old = p;
                p = old.at(1);
                self.external.c.memory.set(old, self.external.c.memory.get(s));
            }
            s = s.at(1);
            i += 1;
        }
        self.external.c.memory.set(p, 0);
        self.external.c.strip_spaces_and_delims_buf
    }

    fn ttf_read_name(&mut self) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let tab: Ptr<DirtabEntry> = self.ttf_seek_tab(c!(b"name"), 2);
        let mut p: Ptr<i8> = Ptr::null();
        self.external.c.name_record_num = self.ttf_getnum(2) as u16 as i32;
        self.external.c.name_tab = self.external.c.memory.xmalloc((self.external.c.name_record_num as u64).wrapping_mul(16)).cast::<NameRecord>();
        self.external.c.name_buf_size = self.external.c.memory.get(tab.length()).wrapping_sub((6 + self.external.c.name_record_num * 6 * 2) as u32) as i32;
        self.external.c.name_buf = self.external.c.memory.xmalloc((self.external.c.name_buf_size as u64).wrapping_mul(1)).cast::<i8>();
        self.ttf_getnum(2);
        i = 0;
        while i < self.external.c.name_record_num {
            let value = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(self.external.c.name_tab.at(i).platform_id(), value);
            let value_2 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(self.external.c.name_tab.at(i).encoding_id(), value_2);
            let value_3 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(self.external.c.name_tab.at(i).language_id(), value_3);
            let value_4 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(self.external.c.name_tab.at(i).name_id(), value_4);
            let value_5 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(self.external.c.name_tab.at(i).length(), value_5);
            let value_6 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(self.external.c.name_tab.at(i).offset(), value_6);
            i += 1;
        }
        p = self.external.c.name_buf;
        while p.since(self.external.c.name_buf) < self.external.c.name_buf_size as i64 {
            let value_7 = self.ttf_getnum(1) as i8;
            self.external.c.memory.set(p, value_7);
            p = p.at(1);
        }
        i = 0;
        'repeat: while i < self.external.c.name_record_num {
            if self.external.c.memory.get(self.external.c.name_tab.at(i).platform_id()) as i32 == 1 && self.external.c.memory.get(self.external.c.name_tab.at(i).encoding_id()) as i32 == 0 && self.external.c.memory.get(self.external.c.name_tab.at(i).name_id()) as i32 == 6 {
                if !self.external.c.memory.get(self.external.c.writettf_fd_cur.fontname()).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(self.external.c.writettf_fd_cur.fontname()).cast::<Void>());
                }
                self.external.c.memory.set(self.external.c.writettf_fd_cur.fontname(), Ptr::null());
                let value_8 = self.strip_spaces_and_delims(self.external.c.name_buf.at(self.external.c.memory.get(self.external.c.name_tab.at(i).offset()) as i32), self.external.c.memory.get(self.external.c.name_tab.at(i).length()) as i32);
                let value_9 = self.external.c.memory.xstrdup(value_8);
                self.external.c.memory.set(self.external.c.writettf_fd_cur.fontname(), value_9);
                self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(10).set(), 1);
                break 'repeat;
            }
            i += 1;
        }
        if self.external.c.memory.get(self.external.c.writettf_fd_cur.font_dim().at(10).set()) == 0 {
            i = 0;
            'repeat_2: while i < self.external.c.name_record_num {
                if self.external.c.memory.get(self.external.c.name_tab.at(i).platform_id()) as i32 == 3 && (self.external.c.memory.get(self.external.c.name_tab.at(i).encoding_id()) as i32 == 0 || self.external.c.memory.get(self.external.c.name_tab.at(i).encoding_id()) as i32 == 1) && self.external.c.memory.get(self.external.c.name_tab.at(i).name_id()) as i32 == 6 {
                    if !self.external.c.memory.get(self.external.c.writettf_fd_cur.fontname()).is_null() {
                        self.external.c.memory.free(self.external.c.memory.get(self.external.c.writettf_fd_cur.fontname()).cast::<Void>());
                    }
                    self.external.c.memory.set(self.external.c.writettf_fd_cur.fontname(), Ptr::null());
                    assert!((self.external.c.memory.get(self.external.c.name_tab.at(i).length()) as u64) < 256);
                    j = 0;
                    p = buf;
                    while j < self.external.c.memory.get(self.external.c.name_tab.at(i).length()) as i32 {
                        let old = p;
                        p = old.at(1);
                        self.external.c.memory.set(old, self.external.c.memory.get(self.external.c.name_buf.at(self.external.c.memory.get(self.external.c.name_tab.at(i).offset()) as i32 + j + 1)));
                        j += 2;
                    }
                    self.external.c.memory.set(p, 0);
                    let value_10 = self.external.c.memory.strlen(buf) as i32;
                    let value_11 = self.strip_spaces_and_delims(buf, value_10);
                    let value_12 = self.external.c.memory.xstrdup(value_11);
                    self.external.c.memory.set(self.external.c.writettf_fd_cur.fontname(), value_12);
                    self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(10).set(), 1);
                    break 'repeat_2;
                }
                i += 1;
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn ttf_read_mapx(&mut self) {
        let mut glyph: Ptr<GlyphEntry> = Ptr::null();
        self.ttf_seek_tab(c!(b"maxp"), 4);
        self.external.c.glyphs_count = self.ttf_getnum(2) as u16;
        self.external.c.glyph_tab = self.external.c.memory.xmalloc(((1 + self.external.c.glyphs_count as i32) as u64).wrapping_mul(32)).cast::<GlyphEntry>();
        glyph = self.external.c.glyph_tab;
        while glyph.since(self.external.c.glyph_tab) < self.external.c.glyphs_count as i64 {
            self.external.c.memory.set(glyph.newindex(), -1);
            self.external.c.memory.set(glyph.newoffset(), 0);
            self.external.c.memory.set(glyph.name_index(), 0);
            self.external.c.memory.set(glyph.name(), self.external.c.notdef);
            glyph = glyph.at(1);
        }
        self.external.c.glyph_index = self.external.c.memory.xmalloc(((self.external.c.glyphs_count as i32 + 1) as u64).wrapping_mul(8)).cast::<i64>();
        self.external.c.memory.set(self.external.c.glyph_index, 0);
        self.external.c.memory.set(self.external.c.glyph_index.at(1), 1);
    }

    fn ttf_read_head(&mut self) {
        self.ttf_seek_tab(c!(b"head"), 18);
        self.external.c.upem = self.ttf_getnum(2) as u16;
        self.ttf_getnum(16);
        let value = self.ttf_getnum(2) as i16 as i64;
        let value_2 = self.ttf_funit(value) as i32;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(6).val(), value_2);
        let value_3 = self.ttf_getnum(2) as i16 as i64;
        let value_4 = self.ttf_funit(value_3) as i32;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(7).val(), value_4);
        let value_5 = self.ttf_getnum(2) as i16 as i64;
        let value_6 = self.ttf_funit(value_5) as i32;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(8).val(), value_6);
        let value_7 = self.ttf_getnum(2) as i16 as i64;
        let value_8 = self.ttf_funit(value_7) as i32;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(9).val(), value_8);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(6).set(), 1);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(7).set(), 1);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(8).set(), 1);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(9).set(), 1);
        self.ttf_getnum(6);
        self.external.c.loca_format = self.ttf_getnum(2) as i16;
    }

    fn ttf_read_hhea(&mut self) {
        self.ttf_seek_tab(c!(b"hhea"), 4);
        let value = self.ttf_getnum(2) as i16 as i64;
        let value_2 = self.ttf_funit(value) as i32;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().val(), value_2);
        let value_3 = self.ttf_getnum(2) as i16 as i64;
        let value_4 = self.ttf_funit(value_3) as i32;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(2).val(), value_4);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().set(), 1);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(2).set(), 1);
        self.ttf_getnum(26);
        self.external.c.nhmtxs = self.ttf_getnum(2) as u16;
    }

    fn ttf_read_pclt(&mut self) {
        if self.ttf_name_lookup(c!(b"PCLT"), 0).is_null() {
            return;
        }
        self.ttf_seek_tab(c!(b"PCLT"), 10);
        let value = self.ttf_getnum(2) as u16 as i64;
        let value_2 = self.ttf_funit(value) as i32;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(5).val(), value_2);
        self.ttf_getnum(4);
        let value_3 = self.ttf_getnum(2) as u16 as i64;
        let value_4 = self.ttf_funit(value_3) as i32;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(1).val(), value_4);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(5).set(), 1);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(1).set(), 1);
    }

    fn ttf_read_hmtx(&mut self) {
        let mut glyph: Ptr<GlyphEntry> = Ptr::null();
        let mut last_advWidth: u16 = 0;
        self.ttf_seek_tab(c!(b"hmtx"), 0);
        glyph = self.external.c.glyph_tab;
        while glyph.since(self.external.c.glyph_tab) < self.external.c.nhmtxs as i64 {
            let value = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(glyph.advWidth(), value);
            let value_2 = self.ttf_getnum(2) as u16 as i16;
            self.external.c.memory.set(glyph.lsb(), value_2);
            glyph = glyph.at(1);
        }
        if (self.external.c.nhmtxs as i32) < self.external.c.glyphs_count as i32 {
            last_advWidth = self.external.c.memory.get(glyph.at(-1).advWidth());
            while glyph.since(self.external.c.glyph_tab) < self.external.c.glyphs_count as i64 {
                self.external.c.memory.set(glyph.advWidth(), last_advWidth);
                let value_3 = self.ttf_getnum(2) as u16 as i16;
                self.external.c.memory.set(glyph.lsb(), value_3);
                glyph = glyph.at(1);
            }
        }
    }

    fn ttf_read_post(&mut self) {
        let mut k: i32 = 0;
        let mut nnames: i32 = 0;
        let mut length: i64 = 0;
        let mut int_part: i64 = 0;
        let mut frac_part: i64 = 0;
        let mut sign: i32 = 1;
        let mut italic_angle: u32 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        let mut glyph: Ptr<GlyphEntry> = Ptr::null();
        let tab: Ptr<DirtabEntry> = self.ttf_seek_tab(c!(b"post"), 0);
        self.external.c.post_format = self.ttf_getnum(4) as u32;
        italic_angle = self.ttf_getnum(4) as u32;
        int_part = (italic_angle >> 16) as i64;
        if int_part > 32767 {
            int_part = 65536 - int_part;
            sign = -1;
        }
        frac_part = (italic_angle % 65536) as i64;
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(3).val(), (sign as f64 * (int_part as f64 + frac_part as f64 * 1.0 / 65536.0)) as i32);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.font_dim().at(3).set(), 1);
        if self.external.c.glyph_tab.is_null() {
            return;
        }
        self.ttf_getnum(24);
        'select: {
            let entry = match self.external.c.post_format {
                65536 => 0,
                131072 => 1,
                196608 => 3,
                _ => 2,
            };
            if entry <= 0 {
                glyph = self.external.c.glyph_tab;
                while glyph.since(self.external.c.glyph_tab) < 258 {
                    self.external.c.memory.set(glyph.name(), self.external.c.memory.get(self.external.c.mac_glyph_names.at(glyph.since(self.external.c.glyph_tab))));
                    self.external.c.memory.set(glyph.name_index(), glyph.since(self.external.c.glyph_tab) as u16);
                    glyph = glyph.at(1);
                }
                break 'select;
            }
            if entry <= 1 {
                nnames = self.ttf_getnum(2) as u16 as i32;
                glyph = self.external.c.glyph_tab;
                while glyph.since(self.external.c.glyph_tab) < nnames as i64 {
                    let value = self.ttf_getnum(2) as u16;
                    self.external.c.memory.set(glyph.name_index(), value);
                    glyph = glyph.at(1);
                }
                length = self.external.c.memory.get(tab.length()) as i64 - (self.external.c.memory.xftell(self.external.c.memory.get(self.external.c.ttf_file), self.external.c.cur_file_name) - self.external.c.memory.get(tab.offset()) as i64);
                self.external.c.glyph_name_buf = self.external.c.memory.xmalloc((length as u64).wrapping_mul(1)).cast::<i8>();
                p = self.external.c.glyph_name_buf;
                while p.since(self.external.c.glyph_name_buf) < length {
                    k = self.ttf_getnum(1) as u8 as i32;
                    while k > 0 {
                        let old = p;
                        p = old.at(1);
                        let value_2 = self.ttf_getnum(1) as i8;
                        self.external.c.memory.set(old, value_2);
                        k -= 1;
                    }
                    let old_2 = p;
                    p = old_2.at(1);
                    self.external.c.memory.set(old_2, 0);
                }
                glyph = self.external.c.glyph_tab;
                while glyph.since(self.external.c.glyph_tab) < nnames as i64 {
                    if (self.external.c.memory.get(glyph.name_index()) as i32) < 258 {
                        self.external.c.memory.set(glyph.name(), self.external.c.memory.get(self.external.c.mac_glyph_names.at(self.external.c.memory.get(glyph.name_index()))));
                    } else {
                        p = self.external.c.glyph_name_buf;
                        k = self.external.c.memory.get(glyph.name_index()) as i32 - 258;
                        while k > 0 {
                            let value_3 = self.external.c.memory.index(p, 0);
                            p = value_3.at(1);
                            k -= 1;
                        }
                        self.external.c.memory.set(glyph.name(), p);
                    }
                    glyph = glyph.at(1);
                }
                break 'select;
            }
            if entry <= 2 {
                self.pdftex_warn(c!(b"unsupported format (%.8X) of `post' table, assuming 3.0"), &[self.external.c.post_format.into()]);
            }
            if entry <= 3 {
                glyph = self.external.c.glyph_tab;
                while glyph.since(self.external.c.glyph_tab) < 258 {
                    self.external.c.memory.set(glyph.name_index(), glyph.since(self.external.c.glyph_tab) as u16);
                    glyph = glyph.at(1);
                }
            }
        }
    }

    fn ttf_read_loca(&mut self) {
        let mut glyph: Ptr<GlyphEntry> = Ptr::null();
        self.ttf_seek_tab(c!(b"loca"), 0);
        if self.external.c.loca_format as i32 != 0 {
            glyph = self.external.c.glyph_tab;
            while glyph.since(self.external.c.glyph_tab) < (self.external.c.glyphs_count as i32 + 1) as i64 {
                let value = self.ttf_getnum(4) as u32 as i32;
                self.external.c.memory.set(glyph.offset(), value);
                glyph = glyph.at(1);
            }
        } else {
            glyph = self.external.c.glyph_tab;
            while glyph.since(self.external.c.glyph_tab) < (self.external.c.glyphs_count as i32 + 1) as i64 {
                let value_2 = (self.ttf_getnum(2) as u16 as i32) << 1;
                self.external.c.memory.set(glyph.offset(), value_2);
                glyph = glyph.at(1);
            }
        }
    }

    fn ttf_read_tabdir(&mut self) {
        let mut i: i32 = 0;
        let mut tab: Ptr<DirtabEntry> = Ptr::null();
        self.ttf_getnum(4);
        self.external.c.ntabs = self.ttf_getnum(2) as u16;
        self.external.c.dir_tab = self.external.c.memory.xmalloc((self.external.c.ntabs as u64).wrapping_mul(16)).cast::<DirtabEntry>();
        self.ttf_getnum(6);
        tab = self.external.c.dir_tab;
        while tab.since(self.external.c.dir_tab) < self.external.c.ntabs as i64 {
            i = 0;
            while i < 4 {
                let value = self.ttf_getnum(1) as i8;
                self.external.c.memory.set(tab.tag().at(i), value);
                i += 1;
            }
            let value_2 = self.ttf_getnum(4) as u32;
            self.external.c.memory.set(tab.checksum(), value_2);
            let value_3 = self.ttf_getnum(4) as u32;
            self.external.c.memory.set(tab.offset(), value_3);
            let value_4 = self.ttf_getnum(4) as u32;
            self.external.c.memory.set(tab.length(), value_4);
            tab = tab.at(1);
        }
    }

    fn ttf_read_cmap(&mut self, ttf_name: Ptr<i8>, pid: i32, eid: i32, warn: i32) -> Ptr<TtfCmapEntry> {
        let frame = self.external.c.memory.enter();
        let tmp_e = self.external.c.memory.local::<TtfCmapEntry>(1);
        let mut seg_tab: Ptr<SegEntry> = Ptr::null();
        let mut s: Ptr<SegEntry> = Ptr::null();
        let mut glyphId: Ptr<u16> = Ptr::null();
        let mut format: u16 = 0;
        let mut segCount: u16 = 0;
        let mut ncmapsubtabs: u16 = 0;
        let mut tmp_pid: u16 = 0;
        let mut tmp_eid: u16 = 0;
        let mut cmap_offset: u32 = 0;
        let mut tmp_offset: u32 = 0;
        let mut n: i64 = 0;
        let mut i: i64 = 0;
        let mut k: i64 = 0;
        let mut length: i64 = 0;
        let mut index: i64 = 0;
        let mut p: Ptr<TtfCmapEntry> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        self.external.c.memory.set(tmp_e.ttf_name(), ttf_name);
        self.external.c.memory.set(tmp_e.pid(), pid as u16);
        self.external.c.memory.set(tmp_e.eid(), eid as u16);
        if self.external.c.ttf_cmap_tree.is_null() {
            self.external.c.ttf_cmap_tree = self.avl_create(COMP_TTF_CMAP_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.ttf_cmap_tree.is_null());
        }
        p = self.avl_find(self.external.c.ttf_cmap_tree, tmp_e.cast::<Void>()).cast::<TtfCmapEntry>();
        if !p.is_null() {
            let result = p;
            self.external.c.memory.leave(frame);
            return result;
        }
        self.ttf_seek_tab(c!(b"cmap"), 2);
        ncmapsubtabs = self.ttf_getnum(2) as u16;
        cmap_offset = self.external.c.memory.xftell(self.external.c.memory.get(self.external.c.ttf_file), self.external.c.cur_file_name).wrapping_sub(4) as u32;
        self.external.c.cmap_tab = self.external.c.memory.xmalloc((ncmapsubtabs as u64).wrapping_mul(12)).cast::<CmapEntry>();
        'read_cmap_format_4: {
            i = 0;
            while i < ncmapsubtabs as i64 {
                tmp_pid = self.ttf_getnum(2) as u16;
                tmp_eid = self.ttf_getnum(2) as u16;
                tmp_offset = self.ttf_getnum(4) as u32;
                if tmp_pid as i32 == pid && tmp_eid as i32 == eid {
                    self.ttf_seek_off(cmap_offset.wrapping_add(tmp_offset) as i32);
                    format = self.ttf_getnum(2) as u16;
                    if format as i32 == 4 {
                        break 'read_cmap_format_4;
                    } else {
                        if warn != 0 {
                            self.pdftex_warn(c!(b"cmap format %i unsupported"), &[(format as i32).into()]);
                        }
                        let result_2 = Ptr::null();
                        self.external.c.memory.leave(frame);
                        return result_2;
                    }
                }
                i += 1;
            }
            if warn != 0 {
                self.pdftex_warn(c!(b"cannot find cmap subtable for (pid,eid) = (%i, %i)"), &[pid.into(), eid.into()]);
            }
            let result_3 = Ptr::null();
            self.external.c.memory.leave(frame);
            return result_3;
        }
        p = self.new_ttf_cmap_entry();
        let value = self.external.c.memory.xstrdup(ttf_name);
        self.external.c.memory.set(p.ttf_name(), value);
        self.external.c.memory.set(p.pid(), pid as u16);
        self.external.c.memory.set(p.eid(), eid as u16);
        let value_2 = self.external.c.memory.xmalloc(524288).cast::<i64>();
        self.external.c.memory.set(p.table(), value_2);
        i = 0;
        while i < 65536 {
            self.external.c.memory.set(self.external.c.memory.get(p.table()).at(i), -1);
            i += 1;
        }
        length = self.ttf_getnum(2) as u16 as i64;
        self.ttf_getnum(2) as u16;
        segCount = (self.ttf_getnum(2) as u16 as i32 / 2) as u16;
        self.ttf_getnum(2) as u16;
        self.ttf_getnum(2) as u16;
        self.ttf_getnum(2) as u16;
        seg_tab = self.external.c.memory.xmalloc((segCount as u64).wrapping_mul(8)).cast::<SegEntry>();
        s = seg_tab;
        while s.since(seg_tab) < segCount as i64 {
            let value_3 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(s.endCode(), value_3);
            s = s.at(1);
        }
        self.ttf_getnum(2) as u16;
        s = seg_tab;
        while s.since(seg_tab) < segCount as i64 {
            let value_4 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(s.startCode(), value_4);
            s = s.at(1);
        }
        s = seg_tab;
        while s.since(seg_tab) < segCount as i64 {
            let value_5 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(s.idDelta(), value_5);
            s = s.at(1);
        }
        s = seg_tab;
        while s.since(seg_tab) < segCount as i64 {
            let value_6 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(s.idRangeOffset(), value_6);
            s = s.at(1);
        }
        length -= (16 + 4 * segCount as i32 * 2) as i64;
        n = length / 2;
        glyphId = self.external.c.memory.xmalloc((n as u64).wrapping_mul(2)).cast::<u16>();
        i = 0;
        while i < n {
            let value_7 = self.ttf_getnum(2) as u16;
            self.external.c.memory.set(glyphId.at(i), value_7);
            i += 1;
        }
        s = seg_tab;
        while s.since(seg_tab) < segCount as i64 {
            i = self.external.c.memory.get(s.startCode()) as i64;
            'repeat: while i <= self.external.c.memory.get(s.endCode()) as i64 {
                if i == 65535 {
                    break 'repeat;
                }
                if self.external.c.memory.get(s.idRangeOffset()) as i32 != 65535 {
                    if self.external.c.memory.get(s.idRangeOffset()) as i32 == 0 {
                        index = self.external.c.memory.get(s.idDelta()) as i64 + i & 65535;
                    } else {
                        k = i - self.external.c.memory.get(s.startCode()) as i64 + (self.external.c.memory.get(s.idRangeOffset()) as i32 / 2) as i64 + s.since(seg_tab) - segCount as i64;
                        assert!(k >= 0 && k < n);
                        index = self.external.c.memory.get(glyphId.at(k)) as i64;
                        if index != 0 {
                            index = index + self.external.c.memory.get(s.idDelta()) as i64 & 65535;
                        }
                    }
                    if index >= self.external.c.glyphs_count as i64 {
                        self.pdftex_fail(c!(b"cmap: glyph index %li out of range [0..%i)"), &[index.into(), (self.external.c.glyphs_count as i32).into()]);
                    }
                    if self.external.c.memory.get(self.external.c.memory.get(p.table()).at(i)) != -1 {
                        self.pdftex_warn(c!(b"cmap: multiple glyphs are mapped to unicode %.4lX, only %li will be used (glyph %li being ignored)"), &[i.into(), self.external.c.memory.get(self.external.c.memory.get(p.table()).at(i)).into(), index.into()]);
                    } else {
                        self.external.c.memory.set(self.external.c.memory.get(p.table()).at(i), index);
                    }
                }
                i += 1;
            }
            s = s.at(1);
        }
        if !seg_tab.is_null() {
            self.external.c.memory.free(seg_tab.cast::<Void>());
        }
        seg_tab = Ptr::null();
        if !glyphId.is_null() {
            self.external.c.memory.free(glyphId.cast::<Void>());
        }
        glyphId = Ptr::null();
        aa = self.avl_probe(self.external.c.ttf_cmap_tree, p.cast::<Void>());
        assert!(!aa.is_null());
        let result_4 = p;
        self.external.c.memory.leave(frame);
        result_4
    }

    fn ttf_read_font(&mut self) {
        self.ttf_read_tabdir();
        if self.ttf_name_lookup(c!(b"PCLT"), 0).is_null() {
            self.external.c.new_ntabs = self.external.c.new_ntabs.wrapping_sub(1);
        }
        if self.ttf_name_lookup(c!(b"fpgm"), 0).is_null() {
            self.external.c.new_ntabs = self.external.c.new_ntabs.wrapping_sub(1);
        }
        if self.ttf_name_lookup(c!(b"cvt "), 0).is_null() {
            self.external.c.new_ntabs = self.external.c.new_ntabs.wrapping_sub(1);
        }
        if self.ttf_name_lookup(c!(b"prep"), 0).is_null() {
            self.external.c.new_ntabs = self.external.c.new_ntabs.wrapping_sub(1);
        }
        self.ttf_read_mapx();
        self.ttf_read_head();
        self.ttf_read_hhea();
        self.ttf_read_pclt();
        self.ttf_read_hmtx();
        self.ttf_read_post();
        self.ttf_read_loca();
        self.ttf_read_name();
    }

    fn ttf_reset_chksm(&mut self, tab: Ptr<DirtabEntry>) {
        self.external.c.checksum = 0;
        self.external.c.tab_length = 0;
        self.external.c.tmp_ulong = 0;
        let value = self.fb_offset() as u32;
        self.external.c.memory.set(tab.offset(), value);
        if self.external.c.memory.get(tab.offset()) % 4 != 0 {
            self.pdftex_warn(c!(b"offset of `%4.4s' is not a multiple of 4"), &[tab.tag().into()]);
        }
    }

    fn ttf_set_chksm(&mut self, tab: Ptr<DirtabEntry>) {
        let value = (self.fb_offset() as u32).wrapping_sub(self.external.c.memory.get(tab.offset()));
        self.external.c.memory.set(tab.length(), value);
        let value_2 = self.ttf_getchksm();
        self.external.c.memory.set(tab.checksum(), value_2);
    }

    fn ttf_copytab(&mut self, name: Ptr<i8>) {
        let mut i: i64 = 0;
        let tab: Ptr<DirtabEntry> = self.ttf_seek_tab(name, 0);
        self.ttf_reset_chksm(tab);
        i = self.external.c.memory.get(tab.length()) as i64;
        while i > 0 {
            let value = self.ttf_getnum(1) as i8 as i64;
            self.ttf_putnum(1, value) as i8;
            i -= 1;
        }
        self.ttf_set_chksm(tab);
    }

    pub(crate) fn ttf_byte_encoding(&mut self) {
        let mut e: Ptr<TtfencEntry> = Ptr::null();
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 262) as u16;
        self.ttf_putnum(2, 0) as u16;
        e = self.external.c.ttfenc_tab;
        while e.since(self.external.c.ttfenc_tab) < 256 {
            if self.external.c.memory.get(e.newindex()) < 256 {
                self.ttf_putnum(1, self.external.c.memory.get(e.newindex())) as u8;
            } else {
                if self.external.c.memory.get(e.name()) != self.external.c.notdef {
                    self.pdftex_warn(c!(b"glyph `%s' has been mapped to `%s' in `ttf_byte_encoding' cmap table"), &[self.external.c.memory.get(e.name()).into(), self.external.c.notdef.into()]);
                }
                self.ttf_putnum(1, 0) as u8;
            }
            e = e.at(1);
        }
    }

    fn ttf_trimmed_table_map(&mut self) {
        let mut e: Ptr<TtfencEntry> = Ptr::null();
        self.ttf_putnum(2, 6) as u16;
        self.ttf_putnum(2, 522) as u16;
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 256) as u16;
        e = self.external.c.ttfenc_tab;
        while e.since(self.external.c.ttfenc_tab) < 256 {
            self.ttf_putnum(2, self.external.c.memory.get(e.newindex())) as u16;
            e = e.at(1);
        }
    }

    fn ttf_seg_map_delta(&mut self) {
        let mut e: Ptr<TtfencEntry> = Ptr::null();
        self.ttf_putnum(2, 4) as u16;
        self.ttf_putnum(2, 544) as u16;
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 4) as u16;
        self.ttf_putnum(2, 4) as u16;
        self.ttf_putnum(2, 1) as u16;
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 61695) as u16;
        self.ttf_putnum(2, 65535) as u16;
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 61440) as u16;
        self.ttf_putnum(2, 65535) as u16;
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 1) as u16;
        self.ttf_putnum(2, 4) as u16;
        self.ttf_putnum(2, 0) as u16;
        e = self.external.c.ttfenc_tab;
        while e.since(self.external.c.ttfenc_tab) < 256 {
            self.ttf_putnum(2, self.external.c.memory.get(e.newindex())) as u16;
            e = e.at(1);
        }
    }

    fn ttf_select_cmap(&mut self) {
        self.external.c.memory.set(self.external.c.new_cmap_tab.platform_id(), 1);
        self.external.c.memory.set(self.external.c.new_cmap_tab.encoding_id(), 0);
        self.external.c.memory.set(self.external.c.new_cmap_tab.format(), (if (self.external.c.new_glyphs_count as i32) < 256 { 0 } else { 6 }) as u16);
        self.external.c.memory.set(self.external.c.new_cmap_tab.at(1).platform_id(), 3);
        self.external.c.memory.set(self.external.c.new_cmap_tab.at(1).encoding_id(), 0);
        self.external.c.memory.set(self.external.c.new_cmap_tab.at(1).format(), 4);
    }

    fn ttf_write_cmap(&mut self) {
        let mut ce: Ptr<CmapEntry> = Ptr::null();
        let mut offset: i64 = 0;
        let tab: Ptr<DirtabEntry> = self.ttf_name_lookup(c!(b"cmap"), 1);
        self.ttf_select_cmap();
        self.ttf_reset_chksm(tab);
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 2) as u16;
        offset = 20;
        ce = self.external.c.new_cmap_tab;
        while ce.since(self.external.c.new_cmap_tab) < 2 {
            self.external.c.memory.set(ce.offset(), offset as u32);
            match self.external.c.memory.get(ce.format()) as i32 {
                0 => {
                    offset += 262;
                }
                4 => {
                    offset += 544;
                }
                6 => {
                    offset += 522;
                }
                _ => {
                    self.pdftex_fail(c!(b"invalid format (it should not have happened)"), &[]);
                }
            }
            self.ttf_putnum(2, self.external.c.memory.get(ce.platform_id()) as i64) as u16;
            self.ttf_putnum(2, self.external.c.memory.get(ce.encoding_id()) as i64) as u16;
            self.ttf_putnum(4, self.external.c.memory.get(ce.offset()) as i64) as u32;
            ce = ce.at(1);
        }
        ce = self.external.c.new_cmap_tab;
        while ce.since(self.external.c.new_cmap_tab) < 2 {
            match self.external.c.memory.get(ce.format()) as i32 {
                0 => {
                    self.ttf_byte_encoding();
                }
                4 => {
                    self.ttf_seg_map_delta();
                }
                6 => {
                    self.ttf_trimmed_table_map();
                }
                _ => {}
            }
            ce = ce.at(1);
        }
        self.ttf_set_chksm(tab);
    }

    fn prepend_subset_tags(&mut self, index: i32, mut p: Ptr<i8>) -> i32 {
        let mut is_unicode: i32 = 0;
        let mut i: i32 = 0;
        assert!(index >= 0 && index < self.external.c.name_record_num && !self.external.c.memory.get(self.external.c.writettf_fd_cur.subset_tag()).is_null());
        is_unicode = i32::from(self.external.c.memory.get(self.external.c.name_tab.at(index).platform_id()) as i32 == 3);
        if is_unicode != 0 {
            i = 0;
            while i < 6 {
                let old = p;
                p = old.at(1);
                self.external.c.memory.set(old, 0);
                let old_2 = p;
                p = old_2.at(1);
                self.external.c.memory.set(old_2, self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.subset_tag()).at(i)));
                i += 1;
            }
            let old_3 = p;
            p = old_3.at(1);
            self.external.c.memory.set(old_3, 0);
            let old_4 = p;
            p = old_4.at(1);
            self.external.c.memory.set(old_4, b'+' as i8);
            return 14;
        } else {
            self.external.c.memory.strncpy(p, self.external.c.memory.get(self.external.c.writettf_fd_cur.subset_tag()), 6);
            p = p.at(6);
            let old_5 = p;
            p = old_5.at(1);
            self.external.c.memory.set(old_5, b'+' as i8);
            return 7;
        }
    }

    fn ttf_write_name(&mut self) {
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        let mut new_name_buf_size: i32 = 0;
        let mut new_name_buf: Ptr<i8> = Ptr::null();
        let mut n: Ptr<NameRecord> = Ptr::null();
        let tab: Ptr<DirtabEntry> = self.ttf_name_lookup(c!(b"name"), 1);
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 2 != 0 {
            l = 0;
            i = 0;
            while i < self.external.c.name_record_num {
                l += self.external.c.memory.get(self.external.c.name_tab.at(i).length()) as i32 + 14;
                i += 1;
            }
            new_name_buf = self.external.c.memory.xmalloc((l as u64).wrapping_mul(1)).cast::<i8>();
            p = new_name_buf;
            i = 0;
            while i < self.external.c.name_record_num {
                n = self.external.c.name_tab.at(i);
                self.external.c.memory.set(n.new_offset(), p.since(new_name_buf) as u16);
                if (self.external.c.memory.get(n.name_id()) as i32 == 1 || self.external.c.memory.get(n.name_id()) as i32 == 3 || self.external.c.memory.get(n.name_id()) as i32 == 4 || self.external.c.memory.get(n.name_id()) as i32 == 6) && (self.external.c.memory.get(n.platform_id()) as i32 == 1 && self.external.c.memory.get(n.encoding_id()) as i32 == 0 || self.external.c.memory.get(n.platform_id()) as i32 == 3 && self.external.c.memory.get(n.encoding_id()) as i32 == 0 || self.external.c.memory.get(n.platform_id()) as i32 == 3 && self.external.c.memory.get(n.encoding_id()) as i32 == 1) {
                    l = self.prepend_subset_tags(i, p);
                    p = p.at(l);
                } else {
                    l = 0;
                }
                self.external.c.memory.bcopy(self.external.c.name_buf.at(self.external.c.memory.get(n.offset()) as i32).cast::<Void>(), p.cast::<Void>(), self.external.c.memory.get(n.length()) as u64);
                p = p.at(self.external.c.memory.get(n.length()) as i32);
                self.external.c.memory.set(n.new_length(), (self.external.c.memory.get(n.length()) as i32 + l) as u16);
                i += 1;
            }
            new_name_buf_size = p.since(new_name_buf) as i32;
        } else {
            new_name_buf = self.external.c.name_buf;
            new_name_buf_size = self.external.c.name_buf_size;
        }
        self.ttf_reset_chksm(tab);
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, self.external.c.name_record_num as i64) as u16;
        self.ttf_putnum(2, (6 + self.external.c.name_record_num * 6 * 2) as i64) as u16;
        i = 0;
        while i < self.external.c.name_record_num {
            self.ttf_putnum(2, self.external.c.memory.get(self.external.c.name_tab.at(i).platform_id()) as i64) as u16;
            self.ttf_putnum(2, self.external.c.memory.get(self.external.c.name_tab.at(i).encoding_id()) as i64) as u16;
            self.ttf_putnum(2, self.external.c.memory.get(self.external.c.name_tab.at(i).language_id()) as i64) as u16;
            self.ttf_putnum(2, self.external.c.memory.get(self.external.c.name_tab.at(i).name_id()) as i64) as u16;
            self.ttf_putnum(2, self.external.c.memory.get(self.external.c.name_tab.at(i).new_length()) as i64) as u16;
            self.ttf_putnum(2, self.external.c.memory.get(self.external.c.name_tab.at(i).new_offset()) as i64) as u16;
            i += 1;
        }
        p = new_name_buf;
        while p.since(new_name_buf) < new_name_buf_size as i64 {
            self.ttf_putnum(1, self.external.c.memory.get(p) as i64) as i8;
            p = p.at(1);
        }
        self.ttf_set_chksm(tab);
        if new_name_buf != self.external.c.name_buf {
            if !new_name_buf.is_null() {
                self.external.c.memory.free(new_name_buf.cast::<Void>());
            }
            new_name_buf = Ptr::null();
        }
    }

    fn ttf_write_dirtab(&mut self) {
        let mut tab: Ptr<DirtabEntry> = Ptr::null();
        let mut i: u32 = 0;
        let mut k: u32 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        let save_offset: u32 = self.fb_offset() as u32;
        self.fb_seek(12);
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 2 != 0 {
            i = 0;
            while i < 14 {
                'step: {
                    tab = self.ttf_name_lookup(self.external.c.memory.get(self.external.c.newtabnames.at(i)), 0);
                    if tab.is_null() {
                        break 'step;
                    }
                    k = 0;
                    while k < 4 {
                        self.ttf_putnum(1, self.external.c.memory.get(tab.tag().at(k)) as i64) as i8;
                        k = k.wrapping_add(1);
                    }
                    self.ttf_putnum(4, self.external.c.memory.get(tab.checksum()) as i64) as u32;
                    self.ttf_putnum(4, self.external.c.memory.get(tab.offset()) as i64) as u32;
                    self.ttf_putnum(4, self.external.c.memory.get(tab.length()) as i64) as u32;
                }
                i = i.wrapping_add(1);
            }
        } else {
            tab = self.external.c.dir_tab;
            while tab.since(self.external.c.dir_tab) < self.external.c.ntabs as i64 {
                k = 0;
                while k < 4 {
                    self.ttf_putnum(1, self.external.c.memory.get(tab.tag().at(k)) as i64) as i8;
                    k = k.wrapping_add(1);
                }
                self.ttf_putnum(4, self.external.c.memory.get(tab.checksum()) as i64) as u32;
                self.ttf_putnum(4, self.external.c.memory.get(tab.offset()) as i64) as u32;
                self.ttf_putnum(4, self.external.c.memory.get(tab.length()) as i64) as u32;
                tab = tab.at(1);
            }
        }
        self.external.c.tmp_ulong = 0;
        self.external.c.checksum = 0;
        p = self.external.c.fb_array;
        i = 0;
        while i < save_offset {
            let old = p;
            p = old.at(1);
            self.external.c.tmp_ulong = (self.external.c.tmp_ulong << 8).wrapping_add(self.external.c.memory.get(old) as u32);
            i = i.wrapping_add(1);
            if i % 4 == 0 {
                self.external.c.checksum = self.external.c.checksum.wrapping_add(self.external.c.tmp_ulong);
                self.external.c.tmp_ulong = 0;
            }
        }
        if i % 4 != 0 {
            self.pdftex_warn(c!(b"font length is not a multiple of 4 (%d)"), &[i.into()]);
            self.external.c.checksum <<= 8_u32.wrapping_mul(4_u32.wrapping_sub(i % 4));
        }
        k = 2981146554_u32.wrapping_sub(self.external.c.checksum);
        self.fb_seek(self.external.c.checkSumAdjustment_offset as i32);
        self.ttf_putnum(4, k as i64) as u32;
        self.fb_seek(save_offset as i32);
    }

    fn ttf_write_glyf(&mut self) {
        let mut id: Ptr<i64> = Ptr::null();
        let mut k: i64 = 0;
        let mut idx: u16 = 0;
        let mut flags: u16 = 0;
        let tab: Ptr<DirtabEntry> = self.ttf_name_lookup(c!(b"glyf"), 1);
        let glyf_offset: i64 = self.external.c.memory.get(tab.offset()) as i64;
        let new_glyf_offset: i64 = self.fb_offset() as i64;
        self.ttf_reset_chksm(tab);
        id = self.external.c.glyph_index;
        while id.since(self.external.c.glyph_index) < self.external.c.new_glyphs_count as i64 {
            let value = (self.fb_offset() as i64 - new_glyf_offset) as i32;
            self.external.c.memory.set(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).newoffset(), value);
            if self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).offset()) != self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id) + 1).offset()) {
                self.ttf_seek_off((glyf_offset + self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).offset()) as i64) as i32);
                let value_2 = self.ttf_getnum(2) as i16 as i64;
                k = self.ttf_putnum(2, value_2) as i16 as i64;
                self.ttf_ncopy(8);
                if k < 0 {
                    loop {
                        let value_3 = self.ttf_getnum(2) as u16 as i64;
                        flags = self.ttf_putnum(2, value_3) as u16;
                        idx = self.ttf_getnum(2) as u16;
                        if (self.external.c.memory.get(self.external.c.glyph_tab.at(idx).newindex()) as i32) < 0 {
                            self.external.c.memory.set(self.external.c.glyph_tab.at(idx).newindex(), self.external.c.new_glyphs_count as i16);
                            let old = self.external.c.new_glyphs_count;
                            self.external.c.new_glyphs_count = old.wrapping_add(1);
                            self.external.c.memory.set(self.external.c.glyph_index.at(old), idx as i64);
                        }
                        self.ttf_putnum(2, self.external.c.memory.get(self.external.c.glyph_tab.at(idx).newindex()) as i64) as u16;
                        if flags as i32 & 1 != 0 {
                            self.ttf_ncopy(4);
                        } else {
                            self.ttf_ncopy(2);
                        }
                        if flags as i32 & 8 != 0 {
                            self.ttf_ncopy(2);
                        } else if flags as i32 & 64 != 0 {
                            self.ttf_ncopy(4);
                        } else if flags as i32 & 128 != 0 {
                            self.ttf_ncopy(8);
                        }
                        if flags as i32 & 32 == 0 {
                            break;
                        }
                    }
                    if flags as i32 & 256 != 0 {
                        let value_4 = self.ttf_getnum(2) as u16 as i64;
                        let value_5 = self.ttf_putnum(2, value_4) as u16 as i32;
                        self.ttf_ncopy(value_5);
                    }
                } else {
                    self.ttf_ncopy(self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id) + 1).offset()) - self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).offset()) - 2 - 8);
                }
            }
            id = id.at(1);
        }
        self.external.c.last_glyf_offset = (self.fb_offset() as i64 - new_glyf_offset) as u32;
        self.ttf_set_chksm(tab);
    }

    fn ttf_reindex_glyphs(&mut self) {
        let frame = self.external.c.memory.enter();
        let index = self.external.c.memory.local::<i32>(1);
        let n = self.external.c.memory.local::<i32>(1);
        let mut e: Ptr<TtfencEntry> = Ptr::null();
        let mut glyph: Ptr<GlyphEntry> = Ptr::null();
        let mut t: Ptr<i64> = Ptr::null();
        let mut cmap: Ptr<TtfCmapEntry> = Ptr::null();
        let mut cmap_not_found: i32 = 0;
        cmap = Ptr::null();
        cmap_not_found = 0;
        e = self.external.c.ttfenc_tab;
        while e.since(self.external.c.ttfenc_tab) < 256 {
            'step: {
                self.external.c.memory.set(e.newindex(), 0);
                'append_new_glyph: {
                    if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 8 != 0 {
                        if self.external.c.memory.get(e.code()) == -1 {
                            break 'step;
                        }
                        assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).pid()) as i32 != -1 && self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).eid()) as i32 != -1);
                        if cmap.is_null() && cmap_not_found == 0 {
                            cmap = self.ttf_read_cmap(self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).ff_name()), self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).pid()) as i32, self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).eid()) as i32, 1);
                            if cmap.is_null() {
                                cmap_not_found = 1;
                            }
                        }
                        if cmap.is_null() {
                            break 'step;
                        }
                        t = self.external.c.memory.get(cmap.table());
                        assert!(!t.is_null() && self.external.c.memory.get(e.code()) < 65536);
                        if self.external.c.memory.get(t.at(self.external.c.memory.get(e.code()))) < 0 {
                            self.pdftex_warn(c!(b"subfont %s: wrong mapping: character %li --> 0x%4.4lX --> .notdef"), &[self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).tfm_name()).into(), e.since(self.external.c.ttfenc_tab).into(), self.external.c.memory.get(e.code()).into()]);
                            break 'step;
                        }
                        assert!(self.external.c.memory.get(t.at(self.external.c.memory.get(e.code()))) >= 0 && self.external.c.memory.get(t.at(self.external.c.memory.get(e.code()))) < self.external.c.glyphs_count as i64);
                        glyph = self.external.c.glyph_tab.at(self.external.c.memory.get(t.at(self.external.c.memory.get(e.code()))));
                        break 'append_new_glyph;
                    }
                    if self.external.c.memory.get(e.name()) == self.external.c.notdef {
                        break 'step;
                    }
                    glyph = self.external.c.glyph_tab;
                    while glyph.since(self.external.c.glyph_tab) < self.external.c.glyphs_count as i64 {
                        if self.external.c.memory.get(glyph.name()) != self.external.c.notdef && self.external.c.memory.strcmp(self.external.c.memory.get(glyph.name()), self.external.c.memory.get(e.name())) == 0 {
                            break 'append_new_glyph;
                        }
                        glyph = glyph.at(1);
                    }
                    self.external.c.memory.set(n, -1);
                    self.external.c.memory.sscanf(self.external.c.memory.get(e.name()), c!(b"uni%X%n"), &[index.into(), n.into()]);
                    if self.external.c.memory.get(n) as u64 == self.external.c.memory.strlen(self.external.c.memory.get(e.name())) {
                        if cmap.is_null() && cmap_not_found == 0 {
                            cmap = self.ttf_read_cmap(self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).ff_name()), 3, 1, 0);
                            if cmap.is_null() {
                                cmap = self.ttf_read_cmap(self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).ff_name()), 0, 3, 0);
                            }
                            if cmap.is_null() {
                                self.pdftex_warn(c!(b"no unicode mapping found, all `uniXXXX' names will be ignored"), &[]);
                                cmap_not_found = 1;
                            }
                        }
                        if cmap.is_null() {
                            break 'step;
                        }
                        t = self.external.c.memory.get(cmap.table());
                        assert!(!t.is_null());
                        if self.external.c.memory.get(t.at(self.external.c.memory.get(index))) != -1 {
                            if self.external.c.memory.get(t.at(self.external.c.memory.get(index))) >= self.external.c.glyphs_count as i64 {
                                self.pdftex_warn(c!(b"`%s' is mapped to index %li which is out of valid range [0..%i)"), &[self.external.c.memory.get(e.name()).into(), self.external.c.memory.get(t.at(self.external.c.memory.get(index))).into(), (self.external.c.glyphs_count as i32).into()]);
                                break 'step;
                            }
                            glyph = self.external.c.glyph_tab.at(self.external.c.memory.get(t.at(self.external.c.memory.get(index))));
                            break 'append_new_glyph;
                        } else {
                            self.pdftex_warn(c!(b"`unicode %s%.4X' is not mapped to any glyph"), &[c!(b"uni").into(), self.external.c.memory.get(index).into()]);
                            break 'step;
                        }
                    }
                    self.external.c.memory.set(n, -1);
                    self.external.c.memory.sscanf(self.external.c.memory.get(e.name()), c!(b"index%i%n"), &[index.into(), n.into()]);
                    if self.external.c.memory.get(n) as u64 == self.external.c.memory.strlen(self.external.c.memory.get(e.name())) {
                        if self.external.c.memory.get(index) >= self.external.c.glyphs_count as i32 {
                            self.pdftex_warn(c!(b"`%s' out of valid range [0..%i)"), &[self.external.c.memory.get(e.name()).into(), (self.external.c.glyphs_count as i32).into()]);
                            break 'step;
                        }
                        glyph = self.external.c.glyph_tab.at(self.external.c.memory.get(index));
                        break 'append_new_glyph;
                    }
                    self.pdftex_warn(c!(b"glyph `%s' not found"), &[self.external.c.memory.get(e.name()).into()]);
                    break 'step;
                }
                assert!(glyph > self.external.c.glyph_tab && glyph.since(self.external.c.glyph_tab) < self.external.c.glyphs_count as i64);
                if (self.external.c.memory.get(glyph.newindex()) as i32) < 0 {
                    self.external.c.memory.set(self.external.c.glyph_index.at(self.external.c.new_glyphs_count), glyph.since(self.external.c.glyph_tab));
                    self.external.c.memory.set(glyph.newindex(), self.external.c.new_glyphs_count as i16);
                    self.external.c.new_glyphs_count = self.external.c.new_glyphs_count.wrapping_add(1);
                }
                self.external.c.memory.set(e.newindex(), self.external.c.memory.get(glyph.newindex()) as i64);
            }
            e = e.at(1);
        }
        self.external.c.memory.leave(frame);
    }

    fn ttf_write_head(&mut self) {
        let mut tab: Ptr<DirtabEntry> = Ptr::null();
        tab = self.ttf_seek_tab(c!(b"head"), 0);
        self.ttf_reset_chksm(tab);
        self.ttf_ncopy(8);
        self.external.c.checkSumAdjustment_offset = self.fb_offset() as u32;
        self.ttf_putnum(4, 0) as u32;
        self.ttf_getnum(4);
        self.ttf_ncopy(38);
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 2 != 0 {
            self.ttf_putnum(2, self.external.c.loca_format as i64) as i16;
            self.ttf_putnum(2, 0) as i16;
        } else {
            self.ttf_ncopy(4);
        }
        self.ttf_set_chksm(tab);
    }

    fn ttf_write_hhea(&mut self) {
        let mut tab: Ptr<DirtabEntry> = Ptr::null();
        tab = self.ttf_seek_tab(c!(b"hhea"), 0);
        self.ttf_reset_chksm(tab);
        self.ttf_ncopy(34);
        self.ttf_putnum(2, self.external.c.new_glyphs_count as i64) as u16;
        self.ttf_set_chksm(tab);
    }

    fn ttf_write_htmx(&mut self) {
        let mut id: Ptr<i64> = Ptr::null();
        let tab: Ptr<DirtabEntry> = self.ttf_seek_tab(c!(b"hmtx"), 0);
        self.ttf_reset_chksm(tab);
        id = self.external.c.glyph_index;
        while id.since(self.external.c.glyph_index) < self.external.c.new_glyphs_count as i64 {
            self.ttf_putnum(2, self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).advWidth()) as i64) as u16;
            self.ttf_putnum(2, self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).lsb()) as i64) as u16;
            id = id.at(1);
        }
        self.ttf_set_chksm(tab);
    }

    fn ttf_write_loca(&mut self) {
        let mut id: Ptr<i64> = Ptr::null();
        let tab: Ptr<DirtabEntry> = self.ttf_seek_tab(c!(b"loca"), 0);
        self.ttf_reset_chksm(tab);
        self.external.c.loca_format = 0;
        if self.external.c.last_glyf_offset >= 131072 || self.external.c.last_glyf_offset & 1 != 0 {
            self.external.c.loca_format = 1;
        } else {
            id = self.external.c.glyph_index;
            'repeat: while id.since(self.external.c.glyph_index) < self.external.c.new_glyphs_count as i64 {
                if self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).newoffset()) & 1 != 0 {
                    self.external.c.loca_format = 1;
                    break 'repeat;
                }
                id = id.at(1);
            }
        }
        if self.external.c.loca_format as i32 != 0 {
            id = self.external.c.glyph_index;
            while id.since(self.external.c.glyph_index) < self.external.c.new_glyphs_count as i64 {
                self.ttf_putnum(4, self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).newoffset()) as i64) as u32;
                id = id.at(1);
            }
            self.ttf_putnum(4, self.external.c.last_glyf_offset as i64) as u32;
        } else {
            id = self.external.c.glyph_index;
            while id.since(self.external.c.glyph_index) < self.external.c.new_glyphs_count as i64 {
                self.ttf_putnum(2, (self.external.c.memory.get(self.external.c.glyph_tab.at(self.external.c.memory.get(id)).newoffset()) / 2) as i64) as u16;
                id = id.at(1);
            }
            self.ttf_putnum(2, (self.external.c.last_glyf_offset / 2) as i64) as u16;
        }
        self.ttf_set_chksm(tab);
    }

    fn ttf_write_mapx(&mut self) {
        let tab: Ptr<DirtabEntry> = self.ttf_seek_tab(c!(b"maxp"), 6);
        self.ttf_reset_chksm(tab);
        self.ttf_putnum(4, 65536) as u32;
        self.ttf_putnum(2, self.external.c.new_glyphs_count as i64) as u16;
        self.ttf_ncopy(26);
        self.ttf_set_chksm(tab);
    }

    fn ttf_write_OS2(&mut self) {
        let tab: Ptr<DirtabEntry> = self.ttf_seek_tab(c!(b"OS/2"), 0);
        let mut version: u16 = 0;
        self.ttf_reset_chksm(tab);
        version = self.ttf_getnum(2) as u16;
        if version as i32 > 5 {
            self.pdftex_warn(c!(b"unknown version of OS/2 table (%.4X)"), &[(version as i32).into()]);
        }
        self.ttf_putnum(2, 1) as u16;
        self.ttf_ncopy(40);
        self.ttf_getnum(16);
        self.ttf_putnum(4, 3) as u32;
        self.ttf_putnum(4, 268435456) as u32;
        self.ttf_putnum(4, 0) as u32;
        self.ttf_putnum(4, 0) as u32;
        self.ttf_ncopy(6);
        self.ttf_getnum(4);
        self.ttf_putnum(2, 0) as u16;
        self.ttf_putnum(2, 61695) as u16;
        self.ttf_ncopy(10);
        self.ttf_putnum(4, 2147483648) as u32;
        self.ttf_putnum(4, 0) as u32;
        self.ttf_set_chksm(tab);
    }

    fn unsafe_name(&mut self, s: Ptr<i8>) -> i32 {
        let mut p: Ptr<Ptr<i8>> = Ptr::null();
        p = self.external.c.ambiguous_names;
        while !self.external.c.memory.get(p).is_null() {
            if self.external.c.memory.strcmp(s, self.external.c.memory.get(p)) == 0 {
                return 1;
            }
            p = p.at(1);
        }
        0
    }

    fn ttf_write_post(&mut self) {
        let tab: Ptr<DirtabEntry> = self.ttf_seek_tab(c!(b"post"), 4);
        let mut glyph: Ptr<GlyphEntry> = Ptr::null();
        let mut s: Ptr<i8> = Ptr::null();
        let mut id: Ptr<i64> = Ptr::null();
        let mut l: i32 = 0;
        self.ttf_reset_chksm(tab);
        if self.external.c.memory.get(self.external.c.writettf_fd_cur.write_ttf_glyph_names()) == 0 || self.external.c.post_format == 196608 {
            self.ttf_putnum(4, 196608) as u32;
            self.ttf_ncopy(28);
        } else {
            self.ttf_putnum(4, 131072) as u32;
            self.ttf_ncopy(28);
            self.ttf_putnum(2, self.external.c.new_glyphs_count as i64) as u16;
            self.external.k = 0;
            id = self.external.c.glyph_index;
            while id.since(self.external.c.glyph_index) < self.external.c.new_glyphs_count as i64 {
                glyph = self.external.c.glyph_tab.at(self.external.c.memory.get(id));
                if self.external.c.memory.get(glyph.name_index()) as i32 >= 258 || self.unsafe_name(self.external.c.memory.get(glyph.name())) != 0 {
                    let old = self.external.k;
                    self.external.k = old.wrapping_add(1);
                    self.external.c.memory.set(glyph.name_index(), (258 + old as i32) as u16);
                }
                self.ttf_putnum(2, self.external.c.memory.get(glyph.name_index()) as i64) as u16;
                id = id.at(1);
            }
            id = self.external.c.glyph_index;
            while id.since(self.external.c.glyph_index) < self.external.c.new_glyphs_count as i64 {
                glyph = self.external.c.glyph_tab.at(self.external.c.memory.get(id));
                if self.external.c.memory.get(glyph.name_index()) as i32 >= 258 {
                    s = self.external.c.memory.get(glyph.name());
                    l = self.external.c.memory.strlen(s) as i32;
                    self.ttf_putnum(1, l as i64) as u8;
                    while {
                        let old_2 = l;
                        l -= 1;
                        old_2 > 0
                    } {
                        let old_3 = s;
                        s = old_3.at(1);
                        self.ttf_putnum(1, self.external.c.memory.get(old_3) as i64) as i8;
                    }
                }
                id = id.at(1);
            }
        }
        self.ttf_set_chksm(tab);
    }

    fn ttf_init_font(&mut self, n: i32) {
        let mut i: i32 = 0;
        let mut k: i32 = 0;
        i = 1;
        k = 0;
        while i <= n {
            i <<= 1;
            k += 1;
        }
        self.ttf_putnum(4, 65536) as u32;
        self.ttf_putnum(2, n as i64) as u16;
        self.ttf_putnum(2, (i << 3) as i64) as u16;
        self.ttf_putnum(2, (k - 1) as i64) as u16;
        self.ttf_putnum(2, ((n << 4) - (i << 3)) as i64) as u16;
        self.fb_seek(12 + n * 4 * 4);
    }

    fn ttf_subset_font(&mut self) {
        self.ttf_init_font(self.external.c.new_ntabs as i32);
        if !self.ttf_name_lookup(c!(b"PCLT"), 0).is_null() {
            self.ttf_copytab(c!(b"PCLT"));
        }
        if !self.ttf_name_lookup(c!(b"fpgm"), 0).is_null() {
            self.ttf_copytab(c!(b"fpgm"));
        }
        if !self.ttf_name_lookup(c!(b"cvt "), 0).is_null() {
            self.ttf_copytab(c!(b"cvt "));
        }
        if !self.ttf_name_lookup(c!(b"prep"), 0).is_null() {
            self.ttf_copytab(c!(b"prep"));
        }
        self.ttf_reindex_glyphs();
        self.ttf_write_glyf();
        self.ttf_write_loca();
        self.ttf_write_OS2();
        self.ttf_write_head();
        self.ttf_write_hhea();
        self.ttf_write_htmx();
        self.ttf_write_mapx();
        self.ttf_write_name();
        self.ttf_write_post();
        self.ttf_write_cmap();
        self.ttf_write_dirtab();
    }

    fn ttf_copy_font(&mut self) {
        let mut tab: Ptr<DirtabEntry> = Ptr::null();
        self.ttf_init_font(self.external.c.ntabs as i32);
        tab = self.external.c.dir_tab;
        while tab.since(self.external.c.dir_tab) < self.external.c.ntabs as i64 {
            if self.external.c.memory.strncmp(tab.tag(), c!(b"head"), 4) == 0 {
                self.ttf_write_head();
            } else {
                self.ttf_copytab(tab.tag());
            }
            tab = tab.at(1);
        }
        self.ttf_write_dirtab();
    }

    pub(crate) fn writettf(&mut self, fd: Ptr<FdEntry>) {
        self.external.c.writettf_fd_cur = fd;
        assert!(!self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).is_null());
        assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 32 != 0);
        assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 1 != 0);
        self.external.c.cur_file_name = self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).ff_name());
        let value = self.maketexstring(self.external.c.cur_file_name);
        let value_2 = self.getnullstr();
        let value_3 = self.getnullstr();
        self.files.pack_file_name(StrNumber(value), StrNumber(value_2), StrNumber(value_3), &mut self.strings);
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 2 != 0 && self.external.c.memory.get(self.external.c.writettf_fd_cur.fe()).is_null() && self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 8 == 0 {
            self.pdftex_fail(c!(b"Subset TrueType must be a reencoded or a subfont"), &[]);
        }
        if self.open_input(self.external.c.ttf_file, 36, c!(b"rb")) == 0 {
            self.pdftex_fail(c!(b"cannot open TrueType font file for reading"), &[]);
        }
        let copy = self.name_of_file_copy();
        self.external.c.cur_file_name = copy.at(1 - 1).cast();
        let value_4 = self.external.c.memory.index(self.external.c.cur_file_name, 0);
        if self.external.c.memory.strcasecmp(value_4.at(-4), c!(b".ttc")) == 0 {
            if self.ttf_getnum(4) as u32 != 1953784678 {
                self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.ttf_file), 0, 0, self.external.c.cur_file_name);
            } else {
                self.ttf_getnum(4);
                self.ttf_getnum(4);
                let value_5 = self.ttf_getnum(4) as u32 as i64;
                self.external.c.memory.xfseek(self.external.c.memory.get(self.external.c.ttf_file), value_5, 0, self.external.c.cur_file_name);
            }
        }
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 2 != 0 {
            self.tex_printf(c!(b"<%s"), &[self.external.c.cur_file_name.into()]);
        } else {
            self.tex_printf(c!(b"<<%s"), &[self.external.c.cur_file_name.into()]);
        }
        self.external.c.memory.set(self.external.c.writettf_fd_cur.ff_found(), 1);
        self.external.c.new_glyphs_count = 2;
        self.external.c.new_ntabs = 14;
        self.external.c.dir_tab = Ptr::null();
        self.external.c.glyph_tab = Ptr::null();
        self.external.c.glyph_index = Ptr::null();
        self.external.c.glyph_name_buf = Ptr::null();
        self.external.c.name_tab = Ptr::null();
        self.external.c.name_buf = Ptr::null();
        self.ttf_read_font();
        self.pdf_output.pdf_save_offset = (self.pdf_output.pdf_gone as i64 + self.pdf_output.pdf_ptr as i64) as i32;
        across(self.pdf_flush());
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 2 != 0 {
            self.ttf_copy_encoding();
            self.ttf_subset_font();
        } else {
            self.ttf_copy_font();
        }
        self.external.c.ttf_length = self.fb_offset();
        if !self.external.c.dir_tab.is_null() {
            self.external.c.memory.free(self.external.c.dir_tab.cast::<Void>());
        }
        self.external.c.dir_tab = Ptr::null();
        if !self.external.c.glyph_tab.is_null() {
            self.external.c.memory.free(self.external.c.glyph_tab.cast::<Void>());
        }
        self.external.c.glyph_tab = Ptr::null();
        if !self.external.c.glyph_index.is_null() {
            self.external.c.memory.free(self.external.c.glyph_index.cast::<Void>());
        }
        self.external.c.glyph_index = Ptr::null();
        if !self.external.c.glyph_name_buf.is_null() {
            self.external.c.memory.free(self.external.c.glyph_name_buf.cast::<Void>());
        }
        self.external.c.glyph_name_buf = Ptr::null();
        if !self.external.c.name_tab.is_null() {
            self.external.c.memory.free(self.external.c.name_tab.cast::<Void>());
        }
        self.external.c.name_tab = Ptr::null();
        if !self.external.c.name_buf.is_null() {
            self.external.c.memory.free(self.external.c.name_buf.cast::<Void>());
        }
        self.external.c.name_buf = Ptr::null();
        self.external.c.memory.xfclose(self.external.c.memory.get(self.external.c.ttf_file), self.external.c.cur_file_name);
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 2 != 0 {
            self.tex_printf(c!(b">"), &[]);
        } else {
            self.tex_printf(c!(b">>"), &[]);
        }
        self.external.c.cur_file_name = Ptr::null();
    }

    pub(crate) fn writeotf(&mut self, fd: Ptr<FdEntry>) {
        let mut tab: Ptr<DirtabEntry> = Ptr::null();
        let mut i: i64 = 0;
        self.external.c.writettf_fd_cur = fd;
        assert!(!self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).is_null());
        assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 64 != 0);
        assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 1 != 0);
        self.external.c.cur_file_name = self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).ff_name());
        let value = self.maketexstring(self.external.c.cur_file_name);
        let value_2 = self.getnullstr();
        let value_3 = self.getnullstr();
        self.files.pack_file_name(StrNumber(value), StrNumber(value_2), StrNumber(value_3), &mut self.strings);
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.writettf_fd_cur.fm()).type_()) as i32 & 2 != 0 {
            self.pdftex_fail(c!(b"OTF fonts must be included entirely"), &[]);
        }
        if self.open_input(self.external.c.ttf_file, 47, c!(b"rb")) == 0 {
            self.pdftex_fail(c!(b"cannot open OpenType font file for reading"), &[]);
        }
        let copy = self.name_of_file_copy();
        self.external.c.cur_file_name = copy.at(1 - 1).cast();
        self.tex_printf(c!(b"<<%s"), &[self.external.c.cur_file_name.into()]);
        self.external.c.memory.set(self.external.c.writettf_fd_cur.ff_found(), 1);
        self.external.c.dir_tab = Ptr::null();
        self.external.c.glyph_tab = Ptr::null();
        self.ttf_read_tabdir();
        if !self.ttf_name_lookup(c!(b"head"), 0).is_null() {
            self.ttf_read_head();
        }
        if !self.ttf_name_lookup(c!(b"hhea"), 0).is_null() {
            self.ttf_read_hhea();
        }
        if !self.ttf_name_lookup(c!(b"PCLT"), 0).is_null() {
            self.ttf_read_pclt();
        }
        if !self.ttf_name_lookup(c!(b"post"), 0).is_null() {
            self.ttf_read_post();
        }
        tab = self.ttf_seek_tab(c!(b"CFF "), 0);
        i = self.external.c.memory.get(tab.length()) as i64;
        while i > 0 {
            let value_4 = self.ttf_getnum(1) as i8 as i64;
            self.ttf_putnum(1, value_4) as i8;
            i -= 1;
        }
        if !self.external.c.dir_tab.is_null() {
            self.external.c.memory.free(self.external.c.dir_tab.cast::<Void>());
        }
        self.external.c.dir_tab = Ptr::null();
        self.external.c.memory.xfclose(self.external.c.memory.get(self.external.c.ttf_file), self.external.c.cur_file_name);
        self.tex_printf(c!(b">>"), &[]);
        self.external.c.cur_file_name = Ptr::null();
    }
}
