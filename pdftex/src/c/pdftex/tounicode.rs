//! From `tounicode`.

use crate::Tex;
use crate::c::pdftex_externals::FMT_FILE;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn comp_glyph_unicode_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(self.external.c.memory.get(pa.cast::<GlyphUnicodeEntry>().name()), self.external.c.memory.get(pb.cast::<GlyphUnicodeEntry>().name()))
    }

    fn new_glyph_unicode_entry(&mut self) -> Ptr<GlyphUnicodeEntry> {
        let mut e: Ptr<GlyphUnicodeEntry> = Ptr::null();
        e = self.external.c.memory.xmalloc(24).cast::<GlyphUnicodeEntry>();
        self.external.c.memory.set(e.name(), Ptr::null());
        self.external.c.memory.set(e.code(), -1);
        self.external.c.memory.set(e.unicode_seq(), Ptr::null());
        e
    }

    pub(crate) fn destroy_glyph_unicode_entry(&mut self, pa: Ptr<Void>, pb: Ptr<Void>) {
        let e: Ptr<GlyphUnicodeEntry> = pa.cast::<GlyphUnicodeEntry>();
        if !self.external.c.memory.get(e.name()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(e.name()).cast::<Void>());
        }
        self.external.c.memory.set(e.name(), Ptr::null());
        if self.external.c.memory.get(e.code()) == -2 {
            assert!(!self.external.c.memory.get(e.unicode_seq()).is_null());
            if !self.external.c.memory.get(e.unicode_seq()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(e.unicode_seq()).cast::<Void>());
            }
            self.external.c.memory.set(e.unicode_seq(), Ptr::null());
        }
    }

    pub(crate) fn glyph_unicode_free(&mut self) {
        if !self.external.c.glyph_unicode_tree.is_null() {
            self.avl_destroy(self.external.c.glyph_unicode_tree, DESTROY_GLYPH_UNICODE_ENTRY);
        }
    }

    pub(crate) fn deftounicode(&mut self, glyph: i32, unistr: i32) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        let buf2 = self.external.c.memory.local::<i8>(256);
        let t = self.external.c.memory.local::<GlyphUnicodeEntry>(1);
        let mut p: Ptr<i8> = Ptr::null();
        let mut q: Ptr<i8> = Ptr::null();
        let mut valid_unistr: i32 = 0;
        let mut i: i32 = 0;
        let mut l: i32 = 0;
        let mut gu: Ptr<GlyphUnicodeEntry> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        p = self.makecstring(glyph);
        assert!(self.external.c.memory.strlen(p) < 256);
        self.external.c.memory.strcpy(buf, p);
        p = self.makecstring(unistr);
        while self.external.c.memory.get(p) as i32 == b' ' as i32 {
            p = p.at(1);
        }
        l = self.external.c.memory.strlen(p) as i32;
        while l > 0 && self.external.c.memory.get(p.at(l - 1)) as i32 == b' ' as i32 {
            l -= 1;
        }
        valid_unistr = 1;
        i = 0;
        'repeat: while i < l {
            if self.external.c.memory.get(p.at(i)) as i32 == b' ' as i32 {
                valid_unistr = 2;
            } else if !(self.external.c.memory.isdigit(self.external.c.memory.get(p.at(i)) as u8 as i32) != 0 || (b'A' as i32) <= self.external.c.memory.get(p.at(i)) as u8 as i32 && (self.external.c.memory.get(p.at(i)) as u8 as i32) <= b'F' as i32) {
                valid_unistr = 0;
                break 'repeat;
            }
            i += 1;
        }
        if l == 0 || valid_unistr == 0 || self.external.c.memory.strlen(buf) == 0 || self.external.c.memory.strcmp(buf, self.external.c.notdef) == 0 {
            self.pdftex_warn(c!(b"ToUnicode: invalid parameter(s): `%s' => `%s'"), &[buf.into(), p.into()]);
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.glyph_unicode_tree.is_null() {
            self.external.c.glyph_unicode_tree = self.avl_create(COMP_GLYPH_UNICODE_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
            assert!(!self.external.c.glyph_unicode_tree.is_null());
        }
        self.external.c.memory.set(t.name(), buf);
        gu = self.avl_find(self.external.c.glyph_unicode_tree, t.cast::<Void>()).cast::<GlyphUnicodeEntry>();
        if !gu.is_null() {
            if self.external.c.memory.get(gu.code()) == -2 {
                assert!(!self.external.c.memory.get(gu.unicode_seq()).is_null());
                if !self.external.c.memory.get(gu.unicode_seq()).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(gu.unicode_seq()).cast::<Void>());
                }
                self.external.c.memory.set(gu.unicode_seq(), Ptr::null());
            }
        } else {
            gu = self.new_glyph_unicode_entry();
            let value = self.external.c.memory.xstrdup(buf);
            self.external.c.memory.set(gu.name(), value);
        }
        if valid_unistr == 2 {
            q = buf2;
            while self.external.c.memory.get(p) as i32 != 0 {
                if self.external.c.memory.get(p) as i32 != b' ' as i32 {
                    let old = q;
                    q = old.at(1);
                    self.external.c.memory.set(old, self.external.c.memory.get(p));
                }
                p = p.at(1);
            }
            self.external.c.memory.set(q, 0);
            self.external.c.memory.set(gu.code(), -2);
            let value_2 = self.external.c.memory.xstrdup(buf2);
            self.external.c.memory.set(gu.unicode_seq(), value_2);
        } else {
            i = self.external.c.memory.sscanf(p, c!(b"%lX"), &[gu.code().into()]);
            assert!(i == 1);
            if self.external.c.memory.get(gu.code()) < 0 || self.external.c.memory.get(gu.code()) > 1114111 {
                self.pdftex_warn(c!(b"ToUnicode: value out of range [0,10FFFF]: %lX"), &[self.external.c.memory.get(gu.code()).into()]);
                self.external.c.memory.set(gu.code(), -1);
            }
        }
        aa = self.avl_probe(self.external.c.glyph_unicode_tree, gu.cast::<Void>());
        assert!(!aa.is_null());
        self.external.c.memory.leave(frame);
    }

    fn check_unicode_value(&mut self, s: Ptr<i8>, multiple_value: i32) -> i64 {
        let frame = self.external.c.memory.enter();
        let code = self.external.c.memory.local::<i64>(1);
        let l: i32 = self.external.c.memory.strlen(s) as i32;
        let mut i: i32 = 0;
        if l == 0 {
            self.external.c.memory.leave(frame);
            return -1;
        }
        if multiple_value != 0 && l % 4 != 0 {
            self.external.c.memory.leave(frame);
            return -1;
        }
        if multiple_value == 0 && !(4 <= l && l <= 6) {
            self.external.c.memory.leave(frame);
            return -1;
        }
        i = 0;
        while i < l {
            if !(self.external.c.memory.isdigit(self.external.c.memory.get(s.at(i)) as u8 as i32) != 0 || (b'A' as i32) <= self.external.c.memory.get(s.at(i)) as u8 as i32 && (self.external.c.memory.get(s.at(i)) as u8 as i32) <= b'F' as i32) {
                self.external.c.memory.leave(frame);
                return -1;
            }
            if multiple_value != 0 {
                if i % 4 == 3 {
                    if self.external.c.memory.sscanf(s.at(i).at(-3), c!(b"%4lX"), &[code.into()]) != 1 {
                        self.external.c.memory.leave(frame);
                        return -1;
                    }
                    if !(0 <= self.external.c.memory.get(code) && self.external.c.memory.get(code) <= 55295 || 57344 <= self.external.c.memory.get(code) && self.external.c.memory.get(code) <= 65535) {
                        self.external.c.memory.leave(frame);
                        return -1;
                    }
                }
            } else if i == l - 1 {
                if self.external.c.memory.sscanf(s, c!(b"%lX"), &[code.into()]) != 1 {
                    self.external.c.memory.leave(frame);
                    return -1;
                }
                if !(0 <= self.external.c.memory.get(code) && self.external.c.memory.get(code) <= 55295 || 57344 <= self.external.c.memory.get(code) && self.external.c.memory.get(code) <= 1114111) {
                    self.external.c.memory.leave(frame);
                    return -1;
                }
            }
            i += 1;
        }
        let result = self.external.c.memory.get(code);
        self.external.c.memory.leave(frame);
        result
    }

    fn utf16be_str(&mut self, code: i64) -> Ptr<i8> {
        let mut v: i64 = 0;
        let mut vh: u32 = 0;
        let mut vl: u32 = 0;
        assert!(code >= 0);
        if code <= 65535 {
            self.external.c.memory.sprintf(self.external.c.utf16be_str_buf, c!(b"%04lX"), &[code.into()]);
        } else {
            v = code - 65536;
            vh = (v / 1024 + 55296) as u32;
            vl = (v % 1024 + 56320) as u32;
            self.external.c.memory.sprintf(self.external.c.utf16be_str_buf, c!(b"%04X%04X"), &[vh.into(), vl.into()]);
        }
        self.external.c.utf16be_str_buf
    }

    fn set_glyph_unicode(&mut self, mut s: Ptr<i8>, tfmname: Ptr<i8>, gp: Ptr<GlyphUnicodeEntry>) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        let buf2 = self.external.c.memory.local::<i8>(256);
        let tmp = self.external.c.memory.local::<GlyphUnicodeEntry>(1);
        let mut p: Ptr<i8> = Ptr::null();
        let mut p2: Ptr<i8> = Ptr::null();
        let mut code: i64 = 0;
        let mut last_component: i32 = 0;
        let mut ptmp: Ptr<GlyphUnicodeEntry> = Ptr::null();
        if s.is_null() || s == self.external.c.notdef {
            self.external.c.memory.leave(frame);
            return;
        }
        p = self.external.c.memory.index(s, b'.' as i32);
        if !p.is_null() {
            self.external.c.memory.set(buf, 0);
            self.external.c.memory.strncat(buf, s, p.since(s) as u64);
            s = buf;
        }
        if self.external.c.memory.strlen(s) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        p = self.external.c.memory.index(s, b'_' as i32);
        if !p.is_null() {
            assert!(self.external.c.memory.strlen(s) < 256);
            if s != buf {
                self.external.c.memory.strcpy(buf, s);
                p = self.external.c.memory.index(buf, b'_' as i32);
                s = buf;
            }
            self.external.c.memory.set(buf2, 0);
            last_component = 0;
            loop {
                self.external.c.memory.set(p, 0);
                self.external.c.memory.set(tmp.code(), -1);
                self.set_glyph_unicode(s, tfmname, tmp);
                match self.external.c.memory.get(tmp.code()) {
                    -1 => {

                    }
                    -2 => {
                        assert!(!self.external.c.memory.get(tmp.unicode_seq()).is_null());
                        assert!(self.external.c.memory.strlen(buf2).wrapping_add(self.external.c.memory.strlen(self.external.c.memory.get(tmp.unicode_seq()))) < 256);
                        self.external.c.memory.strcat(buf2, self.external.c.memory.get(tmp.unicode_seq()));
                    }
                    -3 => {
                        assert!(self.external.c.memory.strlen(buf2).wrapping_add(self.external.c.memory.strlen(self.external.c.memory.get(tmp.unicode_seq()))) < 256);
                        self.external.c.memory.strcat(buf2, self.external.c.memory.get(tmp.unicode_seq()));
                        if !self.external.c.memory.get(tmp.unicode_seq()).is_null() {
                            self.external.c.memory.free(self.external.c.memory.get(tmp.unicode_seq()).cast::<Void>());
                        }
                        self.external.c.memory.set(tmp.unicode_seq(), Ptr::null());
                    }
                    _ => {
                        assert!(self.external.c.memory.get(tmp.code()) >= 0);
                        let value = self.utf16be_str(self.external.c.memory.get(tmp.code()) as i64);
                        self.external.c.memory.strcat(buf2, value);
                    }
                }
                if last_component != 0 {
                    break;
                }
                s = p.at(1);
                p = self.external.c.memory.index(s, b'_' as i32);
                if p.is_null() {
                    p = self.external.c.memory.index(s, 0);
                    last_component = 1;
                }
            }
            self.external.c.memory.set(gp.code(), -3);
            let value_2 = self.external.c.memory.xstrdup(buf2);
            self.external.c.memory.set(gp.unicode_seq(), value_2);
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.snprintf(buf2, 256, c!(b"tfm:%s/%s"), &[tfmname.into(), s.into()]);
        self.external.c.memory.set(tmp.name(), buf2);
        self.external.c.memory.set(tmp.code(), -1);
        ptmp = self.avl_find(self.external.c.glyph_unicode_tree, tmp.cast::<Void>()).cast::<GlyphUnicodeEntry>();
        if !ptmp.is_null() {
            self.external.c.memory.set(gp.code(), self.external.c.memory.get(ptmp.code()));
            self.external.c.memory.set(gp.unicode_seq(), self.external.c.memory.get(ptmp.unicode_seq()));
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.snprintf(buf2, 256, c!(b"%s"), &[s.into()]);
        self.external.c.memory.set(tmp.name(), buf2);
        self.external.c.memory.set(tmp.code(), -1);
        ptmp = self.avl_find(self.external.c.glyph_unicode_tree, tmp.cast::<Void>()).cast::<GlyphUnicodeEntry>();
        if !ptmp.is_null() {
            self.external.c.memory.set(gp.code(), self.external.c.memory.get(ptmp.code()));
            self.external.c.memory.set(gp.unicode_seq(), self.external.c.memory.get(ptmp.unicode_seq()));
            self.external.c.memory.leave(frame);
            return;
        }
        let value_3 = self.external.c.memory.strlen(c!(b"uni"));
        if self.external.c.memory.strncmp(s, c!(b"uni"), value_3) == 0 {
            let value_4 = self.external.c.memory.strlen(c!(b"uni"));
            p2 = s.at(value_4);
            code = self.check_unicode_value(p2, 1);
            if code != -1 {
                if self.external.c.memory.strlen(p2) == 4 {
                    self.external.c.memory.set(gp.code(), code as i32);
                } else {
                    self.external.c.memory.set(gp.code(), -3);
                    let value_5 = self.external.c.memory.xstrdup(p2);
                    self.external.c.memory.set(gp.unicode_seq(), value_5);
                }
            }
            self.external.c.memory.leave(frame);
            return;
        }
        let value_6 = self.external.c.memory.strlen(c!(b"u"));
        if self.external.c.memory.strncmp(s, c!(b"u"), value_6) == 0 {
            let value_7 = self.external.c.memory.strlen(c!(b"u"));
            p2 = s.at(value_7);
            code = self.check_unicode_value(p2, 0);
            if code != -1 {
                assert!(code >= 0);
                self.external.c.memory.set(gp.code(), code as i32);
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn is_last_byte_valid(&mut self, srcCode1: i32, srcCode2: i32, code: i64) -> i32 {
        let value = self.utf16be_str(code);
        let value_2 = self.external.c.memory.index(value, 0);
        let s: Ptr<i8> = value_2.at(-2);
        let l: i64 = self.external.c.memory.strtol(s, Ptr::null(), 16);
        i32::from(l < (255 - (srcCode2 - srcCode1)) as i64)
    }

    pub(crate) fn write_tounicode(&mut self, glyph_names: Ptr<Ptr<i8>>, tfmname: Ptr<i8>, encname: Ptr<i8>) -> i32 {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        let range_size = self.external.c.memory.local::<i16>(257);
        let gtab = self.external.c.memory.local::<GlyphUnicodeEntry>(257);
        let mut p: Ptr<i8> = Ptr::null();
        let mut objnum: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut bfchar_count: i32 = 0;
        let mut bfrange_count: i32 = 0;
        let mut subrange_count: i32 = 0;
        if self.external.c.glyph_unicode_tree.is_null() {
            self.pdftex_warn(c!(b"no GlyphToUnicode entry has been inserted yet!"), &[]);
            self.pdf_page.fixed_gen_tounicode = 0;
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.external.c.memory.strcpy(buf, tfmname);
        self.external.c.memory.strcat(buf, c!(b"-"));
        if !encname.is_null() {
            assert!(self.external.c.memory.strlen(tfmname).wrapping_add(self.external.c.memory.strlen(encname)).wrapping_add(1) < 256);
            self.external.c.memory.strcat(buf, encname);
            p = self.external.c.memory.rindex(buf, b'.' as i32);
            if !p.is_null() && self.external.c.memory.strcmp(p, c!(b".enc")) == 0 {
                self.external.c.memory.set(p, 0);
            } else {
                self.pdftex_warn(c!(b"Dubious encoding file name: `%s'"), &[encname.into()]);
            }
        } else {
            assert!(self.external.c.memory.strlen(tfmname).wrapping_add(self.external.c.memory.strlen(self.external.c.write_tounicode_builtin_suffix)).wrapping_add(1) < 256);
            self.external.c.memory.strcat(buf, self.external.c.write_tounicode_builtin_suffix);
        }
        objnum = across(self.pdf_new_objnum());
        across(self.pdf_begin_dict(objnum, 0));
        across(self.pdf_begin_stream());
        self.pdf_printf(c!(b"%%!PS-Adobe-3.0 Resource-CMap\n%%%%DocumentNeededResources: ProcSet (CIDInit)\n%%%%IncludeResource: ProcSet (CIDInit)\n%%%%BeginResource: CMap (TeX-%s-0)\n%%%%Title: (TeX-%s-0 TeX %s 0)\n%%%%Version: 1.000\n%%%%EndComments\n/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo\n<< /Registry (TeX)\n/Ordering (%s)\n/Supplement 0\n>> def\n/CMapName /TeX-%s-0 def\n/CMapType 2 def\n1 begincodespacerange\n<00> <FF>\nendcodespacerange\n"), &[buf.into(), buf.into(), buf.into(), buf.into(), buf.into()]);
        i = 0;
        while i < 256 {
            self.external.c.memory.set(gtab.at(i).code(), -1);
            self.set_glyph_unicode(self.external.c.memory.get(glyph_names.at(i)), tfmname, gtab.at(i));
            i += 1;
        }
        self.external.c.memory.set(gtab.at(256).code(), -1);
        i = 0;
        while i < 256 {
            if self.external.c.memory.get(gtab.at(i).code()) == -2 || self.external.c.memory.get(gtab.at(i).code()) == -3 {
                self.external.c.memory.set(range_size.at(i), 1);
                i += 1;
            } else if self.external.c.memory.get(gtab.at(i).code()) == -1 {
                self.external.c.memory.set(range_size.at(i), 0);
                i += 1;
            } else {
                j = i;
                while i < 256 && self.external.c.memory.get(gtab.at(i + 1).code()) >= 0 && self.external.c.memory.get(gtab.at(i).code()) + 1 == self.external.c.memory.get(gtab.at(i + 1).code()) && self.is_last_byte_valid(j, i, self.external.c.memory.get(gtab.at(i).code()) as i64) != 0 {
                    i += 1;
                }
                i += 1;
                self.external.c.memory.set(range_size.at(j), (i - j) as i16);
            }
        }
        bfrange_count = 0;
        bfchar_count = 0;
        i = 0;
        while i < 256 {
            if self.external.c.memory.get(range_size.at(i)) as i32 == 1 {
                bfchar_count += 1;
                i += 1;
            } else if self.external.c.memory.get(range_size.at(i)) as i32 > 1 {
                bfrange_count += 1;
                i += self.external.c.memory.get(range_size.at(i)) as i32;
            } else {
                i += 1;
            }
        }
        i = 0;
        'write_bfrange: loop {
            if bfrange_count > 100 {
                subrange_count = 100;
            } else {
                subrange_count = bfrange_count;
            }
            bfrange_count -= subrange_count;
            self.pdf_printf(c!(b"%i beginbfrange\n"), &[subrange_count.into()]);
            j = 0;
            while j < subrange_count {
                while (self.external.c.memory.get(range_size.at(i)) as i32) <= 1 && i < 256 {
                    i += 1;
                }
                assert!(i < 256);
                let value = self.utf16be_str(self.external.c.memory.get(gtab.at(i).code()) as i64);
                self.pdf_printf(c!(b"<%02X> <%02X> <%s>\n"), &[i.into(), (i + self.external.c.memory.get(range_size.at(i)) as i32 - 1).into(), value.into()]);
                i += self.external.c.memory.get(range_size.at(i)) as i32;
                j += 1;
            }
            self.pdf_printf(c!(b"endbfrange\n"), &[]);
            if bfrange_count > 0 {
                continue 'write_bfrange;
            }
            break 'write_bfrange;
        }
        i = 0;
        'write_bfchar: loop {
            if bfchar_count > 100 {
                subrange_count = 100;
            } else {
                subrange_count = bfchar_count;
            }
            bfchar_count -= subrange_count;
            self.pdf_printf(c!(b"%i beginbfchar\n"), &[subrange_count.into()]);
            j = 0;
            while j < subrange_count {
                while i < 256 {
                    if self.external.c.memory.get(range_size.at(i)) as i32 > 1 {
                        i += self.external.c.memory.get(range_size.at(i)) as i32;
                    } else if self.external.c.memory.get(range_size.at(i)) as i32 == 0 {
                        i += 1;
                    } else {
                        break;
                    }
                }
                assert!(i < 256 && self.external.c.memory.get(gtab.at(i).code()) != -1);
                if self.external.c.memory.get(gtab.at(i).code()) == -2 || self.external.c.memory.get(gtab.at(i).code()) == -3 {
                    assert!(!self.external.c.memory.get(gtab.at(i).unicode_seq()).is_null());
                    self.pdf_printf(c!(b"<%02X> <%s>\n"), &[i.into(), self.external.c.memory.get(gtab.at(i).unicode_seq()).into()]);
                } else {
                    let value_2 = self.utf16be_str(self.external.c.memory.get(gtab.at(i).code()) as i64);
                    self.pdf_printf(c!(b"<%02X> <%s>\n"), &[i.into(), value_2.into()]);
                }
                i += 1;
                j += 1;
            }
            self.pdf_printf(c!(b"endbfchar\n"), &[]);
            if bfchar_count > 0 {
                continue 'write_bfchar;
            }
            break 'write_bfchar;
        }
        i = 0;
        while i < 256 {
            if self.external.c.memory.get(gtab.at(i).code()) == -3 {
                if !self.external.c.memory.get(gtab.at(i).unicode_seq()).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(gtab.at(i).unicode_seq()).cast::<Void>());
                }
                self.external.c.memory.set(gtab.at(i).unicode_seq(), Ptr::null());
            }
            i += 1;
        }
        self.pdf_printf(c!(b"endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n%%%%EndResource\n%%%%EOF\n"), &[]);
        across(self.pdf_end_stream());
        let result = objnum;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn c_dumptounicode(&mut self) {
        let frame = self.external.c.memory.enter();
        let traverse = self.external.c.memory.local::<AvlTraverser>(1);
        let count = self.external.c.memory.local::<i32>(1);
        let x = self.external.c.memory.local::<i32>(1);
        let x_2 = self.external.c.memory.local::<i32>(1);
        let mut gu: Ptr<GlyphUnicodeEntry> = Ptr::null();
        if self.external.c.glyph_unicode_tree.is_null() {
            self.external.c.memory.set(count, 0);
            self.do_dump(count.cast::<i8>(), 4, 1, FMT_FILE);
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(count, self.external.c.memory.get(self.external.c.glyph_unicode_tree.avl_count()) as i32);
        self.do_dump(count.cast::<i8>(), 4, 1, FMT_FILE);
        self.avl_t_init(traverse, self.external.c.glyph_unicode_tree);
        while {
            gu = self.avl_t_next(traverse).cast::<GlyphUnicodeEntry>();
            !gu.is_null()
        } {
            if !self.external.c.memory.get(gu.name()).is_null() {
                let value = self.external.c.memory.strlen(self.external.c.memory.get(gu.name())).wrapping_add(1) as i32;
                self.external.c.memory.set(x, value);
                self.do_dump(x.cast::<i8>(), 4, 1, FMT_FILE);
                self.do_dump(self.external.c.memory.get(gu.name()), 1, self.external.c.memory.get(x), FMT_FILE);
            } else {
                self.external.c.memory.set(x, 0);
                self.do_dump(x.cast::<i8>(), 4, 1, FMT_FILE);
            }
            self.do_dump(gu.code().cast::<i8>(), 4, 1, FMT_FILE);
            if self.external.c.memory.get(gu.code()) == -2 {
                if !self.external.c.memory.get(gu.unicode_seq()).is_null() {
                    let value_2 = self.external.c.memory.strlen(self.external.c.memory.get(gu.unicode_seq())).wrapping_add(1) as i32;
                    self.external.c.memory.set(x_2, value_2);
                    self.do_dump(x_2.cast::<i8>(), 4, 1, FMT_FILE);
                    self.do_dump(self.external.c.memory.get(gu.unicode_seq()), 1, self.external.c.memory.get(x_2), FMT_FILE);
                } else {
                    self.external.c.memory.set(x_2, 0);
                    self.do_dump(x_2.cast::<i8>(), 4, 1, FMT_FILE);
                }
            }
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn c_undumptounicode(&mut self) {
        let frame = self.external.c.memory.enter();
        let remaining = self.external.c.memory.local::<i32>(1);
        let x = self.external.c.memory.local::<i32>(1);
        let x_2 = self.external.c.memory.local::<i32>(1);
        let mut tmp: Ptr<GlyphUnicodeEntry> = Ptr::null();
        self.do_undump(remaining.cast::<i8>(), 4, 1, FMT_FILE);
        if self.external.c.memory.get(remaining) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        assert!(self.external.c.glyph_unicode_tree.is_null());
        self.external.c.glyph_unicode_tree = self.avl_create(COMP_GLYPH_UNICODE_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
        assert!(!self.external.c.glyph_unicode_tree.is_null());
        while {
            let old = self.external.c.memory.get(remaining);
            self.external.c.memory.set(remaining, old - 1);
            old != 0
        } {
            let mut result: Ptr<Ptr<Void>> = Ptr::null();
            let gu: Ptr<GlyphUnicodeEntry> = self.new_glyph_unicode_entry();
            {
                let mut a: Ptr<i8> = Ptr::null();
                self.do_undump(x.cast::<i8>(), 4, 1, FMT_FILE);
                if self.external.c.memory.get(x) > 0 {
                    a = self.external.c.memory.xmalloc(self.external.c.memory.get(x) as u64).cast::<i8>();
                    self.do_undump(a, 1, self.external.c.memory.get(x), FMT_FILE);
                    self.external.c.memory.set(gu.name(), a);
                } else {
                    self.external.c.memory.set(gu.name(), Ptr::null());
                }
            }
            self.do_undump(gu.code().cast::<i8>(), 4, 1, FMT_FILE);
            if self.external.c.memory.get(gu.code()) == -2 {
                {
                    let mut a: Ptr<i8> = Ptr::null();
                    self.do_undump(x_2.cast::<i8>(), 4, 1, FMT_FILE);
                    if self.external.c.memory.get(x_2) > 0 {
                        a = self.external.c.memory.xmalloc(self.external.c.memory.get(x_2) as u64).cast::<i8>();
                        self.do_undump(a, 1, self.external.c.memory.get(x_2), FMT_FILE);
                        self.external.c.memory.set(gu.unicode_seq(), a);
                    } else {
                        self.external.c.memory.set(gu.unicode_seq(), Ptr::null());
                    }
                }
            }
            result = self.avl_probe(self.external.c.glyph_unicode_tree, gu.cast::<Void>());
            assert!(self.external.c.memory.get(result) == gu.cast::<Void>());
        }
        self.external.c.memory.leave(frame);
    }
}
