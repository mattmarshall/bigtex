//! From `utils`.

use crate::Tex;
use crate::config::POOL_SIZE;
use crate::strings::StrNumber;
use crate::memory::Pointer;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::across;

impl Tex {
    pub(crate) fn fb_offset(&mut self) -> i32 {
        self.external.c.fb_ptr.since(self.external.c.fb_array) as i32
    }

    pub(crate) fn fb_seek(&mut self, offset: i32) {
        self.external.c.fb_ptr = self.external.c.fb_array.at(offset);
    }

    pub(crate) fn fb_putchar(&mut self, b: u8) {
        if self.external.c.fb_array.is_null() {
            self.external.c.fb_limit = 256;
            if 1 > self.external.c.fb_limit as u32 {
                self.external.c.fb_limit = 1;
            }
            self.external.c.fb_array = self.external.c.memory.xmalloc(self.external.c.fb_limit.wrapping_mul(1)).cast::<i8>();
            self.external.c.fb_ptr = self.external.c.fb_array;
        } else if (self.external.c.fb_ptr.since(self.external.c.fb_array) + 1) as u32 > self.external.c.fb_limit as u32 {
            self.external.c.last_ptr_index = self.external.c.fb_ptr.since(self.external.c.fb_array) as u64;
            self.external.c.fb_limit = self.external.c.fb_limit.wrapping_mul(2);
            if (self.external.c.fb_ptr.since(self.external.c.fb_array) + 1) as u32 > self.external.c.fb_limit as u32 {
                self.external.c.fb_limit = (self.external.c.fb_ptr.since(self.external.c.fb_array) + 1) as u64;
            }
            if self.external.c.fb_limit as u32 > 2147483647 {
                self.pdftex_fail(c!(b"fb_array exceeds size limit"), &[]);
            }
            self.external.c.fb_array = self.external.c.memory.xrealloc(self.external.c.fb_array.cast::<Void>(), self.external.c.fb_limit.wrapping_mul(1)).cast::<i8>();
            self.external.c.fb_ptr = self.external.c.fb_array.at(self.external.c.last_ptr_index);
        }
        let old = self.external.c.fb_ptr;
        self.external.c.fb_ptr = old.at(1);
        self.external.c.memory.set(old, b as i8);
    }

    pub(crate) fn fb_flush(&mut self) {
        let mut p: Ptr<i8> = Ptr::null();
        let mut n: i32 = 0;
        p = self.external.c.fb_array;
        while p < self.external.c.fb_ptr {
            n = self.pdf_output.pdf_buf_size - self.pdf_output.pdf_ptr;
            if self.external.c.fb_ptr.since(p) < n as i64 {
                n = self.external.c.fb_ptr.since(p) as i32;
            }
            let array = std::mem::take(self.pdf_buffer());
            let lent: Ptr<u8> = self.external.c.memory.borrow(array);
            self.external.c.memory.bcopy(p.cast::<Void>(), lent.at(self.pdf_output.pdf_ptr).cast::<Void>(), n as u32 as u64);
            *self.pdf_buffer() = self.external.c.memory.give_back(lent);
            self.pdf_output.pdf_ptr = self.pdf_output.pdf_ptr + n;
            if self.pdf_output.pdf_ptr == self.pdf_output.pdf_buf_size {
                across(self.pdf_flush());
            }
            p = p.at(n);
        }
        self.external.c.fb_ptr = self.external.c.fb_array;
    }

    pub(crate) fn make_subset_tag(&mut self, fd: Ptr<FdEntry>) {
        let frame = self.external.c.memory.enter();
        let j = self.external.c.memory.local::<i32>(1);
        let a = self.external.c.memory.local::<i32>(6);
        let pms = self.external.c.memory.local::<Md5StateS>(1);
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let digest = self.external.c.memory.local::<u8>(16);
        let mut i: i32 = 0;
        self.external.c.memory.set(j, 0);
        let mut glyph: Ptr<i8> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        if self.external.c.make_subset_tag_st_tree.is_null() {
            self.external.c.make_subset_tag_st_tree = self.avl_create(COMP_STRING_ENTRY, Ptr::null(), self.external.c.avl_xallocator);
        }
        assert!(!fd.is_null());
        assert!(!self.external.c.memory.get(fd.gl_tree()).is_null());
        assert!(!self.external.c.memory.get(fd.fontname()).is_null());
        assert!(self.external.c.memory.get(fd.subset_tag()).is_null());
        let value = self.external.c.memory.xmalloc(7).cast::<i8>();
        self.external.c.memory.set(fd.subset_tag(), value);
        loop {
            self.md5_init(pms);
            self.avl_t_init(t, self.external.c.memory.get(fd.gl_tree()));
            glyph = self.avl_t_first(t, self.external.c.memory.get(fd.gl_tree())).cast::<i8>();
            while !glyph.is_null() {
                let value_2 = self.external.c.memory.strlen(glyph) as i32;
                self.md5_append(pms, glyph.cast::<u8>(), value_2);
                self.md5_append(pms, c!(b" ").cast::<u8>(), 1);
                glyph = self.avl_t_next(t).cast::<i8>();
            }
            let value_3 = self.external.c.memory.strlen(self.external.c.memory.get(fd.fontname())) as i32;
            self.md5_append(pms, self.external.c.memory.get(fd.fontname()).cast::<u8>(), value_3);
            self.md5_append(pms, j.cast::<u8>(), 4);
            self.md5_finish(pms, digest);
            self.external.c.memory.set(a, 0);
            i = 0;
            while i < 13 {
                self.external.c.memory.set(a, self.external.c.memory.get(a) + self.external.c.memory.get(digest.at(i)) as i32);
                i += 1;
            }
            i = 1;
            while i < 6 {
                self.external.c.memory.set(a.at(i), self.external.c.memory.get(a.at(i - 1)) - self.external.c.memory.get(digest.at(i - 1)) as i32 + self.external.c.memory.get(digest.at((i + 12) % 16)) as i32);
                i += 1;
            }
            i = 0;
            while i < 6 {
                self.external.c.memory.set(self.external.c.memory.get(fd.subset_tag()).at(i), (self.external.c.memory.get(a.at(i)) % 26 + b'A' as i32) as i8);
                i += 1;
            }
            self.external.c.memory.set(self.external.c.memory.get(fd.subset_tag()).at(6), b'\0' as i8);
            self.external.c.memory.set(j, self.external.c.memory.get(j) + 1);
            assert!(self.external.c.memory.get(j) < 100);
            if self.avl_find(self.external.c.make_subset_tag_st_tree, self.external.c.memory.get(fd.subset_tag()).cast::<Void>()).cast::<i8>().is_null() {
                break;
            }
        }
        aa = self.avl_probe(self.external.c.make_subset_tag_st_tree, self.external.c.memory.get(fd.subset_tag()).cast::<Void>());
        assert!(!aa.is_null());
        if self.external.c.memory.get(j) > 2 {
            self.pdftex_warn(c!(b"\nmake_subset_tag(): subset-tag collision, resolved in round %d.\n"), &[self.external.c.memory.get(j).into()]);
        }
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn pdf_puts(&mut self, mut s: Ptr<i8>) {
        if self.external.c.memory.strlen(s).wrapping_add(1).wrapping_add(self.pdf_output.pdf_ptr as u64) as u32 > self.pdf_output.pdf_buf_size as u32 {
            if i32::from(self.pdf_output.pdf_os_mode) != 0 {
                let value = self.external.c.memory.strlen(s).wrapping_add(1) as i32;
                across(self.pdf_output.pdf_os_get_os_buf(value));
            } else if self.external.c.memory.strlen(s).wrapping_add(1) as u32 > self.pdf_output.pdf_buf_size as u32 {
                self.pdftex_fail(c!(b"PDF output buffer overflowed"), &[]);
            } else {
                across(self.pdf_flush());
            }
        }
        while self.external.c.memory.get(s) != 0 {
            let old = s;
            s = old.at(1);
            let old_2 = self.pdf_output.pdf_ptr;
            self.pdf_output.pdf_ptr = old_2 + 1;
            let index = old_2;
            self.pdf_buffer()[index as usize] = self.external.c.memory.get(old) as u8;
        }
        self.pdf_objects.pdf_last_byte = self.external.c.memory.get(s.at(-1)) as u8 as i32;
    }

    pub(crate) fn pdf_newline(&mut self) {
        if self.pdf_objects.pdf_last_byte as u8 as i32 != b'\n' as i32 {
            self.pdf_puts(c!(b"\n"));
        }
    }

    pub(crate) fn pdf_printf(&mut self, fmt: Ptr<i8>, arguments: &[Argument]) {
        self.external.c.memory.vsnprintf(self.external.c.print_buf, 1024, fmt, arguments);
        self.pdf_puts(self.external.c.print_buf);
    }

    pub(crate) fn maketexstring(&mut self, mut s: Ptr<i8>) -> i32 {
        let mut l: u64 = 0;
        if s.is_null() || self.external.c.memory.get(s) as i32 == 0 {
            return self.getnullstr();
        }
        l = self.external.c.memory.strlen(s);
        if (self.strings.pool_ptr.0 as u64).wrapping_add(l) as u32 > POOL_SIZE as u32 {
            self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (183_i32).into()]);
        }
        while {
            let old = l;
            l = old.wrapping_sub(1);
            old > 0
        } {
            let old_2 = s;
            s = old_2.at(1);
            let old_3 = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old_3 + 1;
            self.strings.str_pool[old_3 as usize] = self.external.c.memory.get(old_2) as u8;
        }
        self.external.c.last_tex_string = across(self.strings.make_string()).0;
        self.external.c.last_tex_string
    }

    pub(crate) fn tex_printf(&mut self, fmt: Ptr<i8>, arguments: &[Argument]) {
        self.external.c.memory.vsnprintf(self.external.c.print_buf, 1024, fmt, arguments);
        let value = self.maketexstring(self.external.c.print_buf);
        self.printer.print(value, &mut self.equivalents, &mut self.strings);
        self.strings.flush_str(StrNumber(self.external.c.last_tex_string));
        self.xfflush(STDOUT);
    }

    fn safe_print(&mut self, str: Ptr<i8>) {
        let mut c: Ptr<i8> = Ptr::null();
        c = str;
        while self.external.c.memory.get(c) != 0 {
            self.printer.print(self.external.c.memory.get(c) as i32, &mut self.equivalents, &mut self.strings);
            c = c.at(1);
        }
    }

    pub(crate) fn pdftex_fail(&mut self, fmt: Ptr<i8>, arguments: &[Argument]) -> ! {
        self.printer.print_ln();
        self.safe_print(c!(b"!pdfTeX error: "));
        self.safe_print(self.external.kpse.invocation_name);
        if !self.external.c.cur_file_name.is_null() {
            self.safe_print(c!(b" (file "));
            self.safe_print(self.external.c.cur_file_name);
            self.safe_print(c!(b")"));
        }
        self.safe_print(c!(b": "));
        self.external.c.memory.vsnprintf(self.external.c.print_buf, 1024, fmt, arguments);
        self.safe_print(self.external.c.print_buf);
        self.printer.print_ln();
        self.removepdffile();
        self.safe_print(c!(b" ==> Fatal error occurred, no output PDF file produced!"));
        self.printer.print_ln();
        if self.external.kpse.debug != 0 {
            self.safe_print(c!(b"kpathsea_debug enabled, calling abort()..."));
            self.printer.print_ln();
            self.abort();
        } else {
            self.exit(1);
        }
    }

    pub(crate) fn pdftex_warn(&mut self, fmt: Ptr<i8>, arguments: &[Argument]) {
        self.printer.print_ln();
        self.printer.print_ln();
        self.tex_printf(c!(b"pdfTeX warning: %s"), &[self.external.kpse.invocation_name.into()]);
        if !self.external.c.cur_file_name.is_null() {
            self.tex_printf(c!(b" (file %s)"), &[self.external.c.cur_file_name.into()]);
        }
        self.tex_printf(c!(b": "), &[]);
        self.external.c.memory.vsnprintf(self.external.c.print_buf, 1024, fmt, arguments);
        let value = self.maketexstring(self.external.c.print_buf);
        self.printer.print(value, &mut self.equivalents, &mut self.strings);
        self.strings.flush_str(StrNumber(self.external.c.last_tex_string));
        self.printer.print_ln();
    }

    pub(crate) fn garbagewarning(&mut self) {
        self.pdftex_warn(c!(b"dangling objects discarded, no output file produced."), &[]);
        self.removepdffile();
    }

    pub(crate) fn setjobid(&mut self, year: i32, month: i32, day: i32, time: i32) {
        let mut name_string: Ptr<i8> = Ptr::null();
        let mut format_string: Ptr<i8> = Ptr::null();
        let mut s: Ptr<i8> = Ptr::null();
        let mut slen: u64 = 0;
        let mut i: i32 = 0;
        if !self.external.c.job_id_string.is_null() {
            return;
        }
        let value = self.makecstring(self.files.job_name.0);
        name_string = self.external.c.memory.xstrdup(value);
        let value_2 = self.makecstring(self.job.format_ident.0);
        format_string = self.external.c.memory.xstrdup(value_2);
        slen = 256_u64.wrapping_add(self.external.c.memory.strlen(name_string)).wrapping_add(self.external.c.memory.strlen(format_string)).wrapping_add(self.external.c.memory.strlen(self.external.banner)).wrapping_add(self.external.c.memory.strlen(self.external.version_string)).wrapping_add(self.external.c.memory.strlen(self.external.kpathsea_version));
        s = self.external.c.memory.xmalloc(slen.wrapping_mul(1)).cast::<i8>();
        i = self.external.c.memory.snprintf(s, slen, c!(b"%.4d/%.2d/%.2d %.2d:%.2d %s %s %s%s %s"), &[year.into(), month.into(), day.into(), (time / 60).into(), (time % 60).into(), name_string.into(), format_string.into(), self.external.banner.into(), self.external.version_string.into(), self.external.kpathsea_version.into()]);
        if i as u32 >= slen as u32 {
            self.pdftex_fail(c!(b"snprintf failed: file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (304_i32).into()]);
        }
        self.external.c.job_id_string = self.external.c.memory.xstrdup(s);
        if !s.is_null() {
            self.external.c.memory.free(s.cast::<Void>());
        }
        s = Ptr::null();
        if !name_string.is_null() {
            self.external.c.memory.free(name_string.cast::<Void>());
        }
        name_string = Ptr::null();
        if !format_string.is_null() {
            self.external.c.memory.free(format_string.cast::<Void>());
        }
        format_string = Ptr::null();
    }

    pub(crate) fn makepdftexbanner(&mut self) {
        let mut s: Ptr<i8> = Ptr::null();
        let mut slen: u64 = 0;
        let mut i: i32 = 0;
        if self.external.c.makepdftexbanner_pdftexbanner_init != 0 {
            return;
        }
        slen = 256_u64.wrapping_add(self.external.c.memory.strlen(self.external.banner)).wrapping_add(self.external.c.memory.strlen(self.external.version_string)).wrapping_add(self.external.c.memory.strlen(self.external.kpathsea_version));
        s = self.external.c.memory.xmalloc(slen.wrapping_mul(1)).cast::<i8>();
        i = self.external.c.memory.snprintf(s, slen, c!(b"%s%s %s"), &[self.external.banner.into(), self.external.version_string.into(), self.external.kpathsea_version.into()]);
        if i as u32 >= slen as u32 {
            self.pdftex_fail(c!(b"snprintf failed: file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (328_i32).into()]);
        }
        self.pdf_ship.pdftex_banner.0 = self.maketexstring(s);
        if !s.is_null() {
            self.external.c.memory.free(s.cast::<Void>());
        }
        s = Ptr::null();
        self.external.c.makepdftexbanner_pdftexbanner_init = 1;
    }

    pub(crate) fn getresnameprefix(&mut self) -> i32 {
        let frame = self.external.c.memory.enter();
        let prefix = self.external.c.memory.local::<i8>(7);
        let mut crc: u64 = 0;
        let mut i: i32 = 0;
        let base: u64 = self.external.c.memory.strlen(self.external.c.getresnameprefix_name_str);
        crc = self.crc32(0, Ptr::null(), 0);
        let value = self.external.c.memory.strlen(self.external.c.job_id_string) as u32;
        crc = self.crc32(crc, self.external.c.job_id_string.cast::<u8>(), value);
        i = 0;
        while i < 6 {
            self.external.c.memory.set(prefix.at(i), self.external.c.memory.get(self.external.c.getresnameprefix_name_str.at(crc % base)));
            crc /= base;
            i += 1;
        }
        self.external.c.memory.set(prefix.at(6), 0);
        let result = self.maketexstring(prefix);
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn xgetc(&mut self, stream: Ptr<IoFile>) -> i32 {
        let c: i32 = self.external.c.memory.getc(stream);
        if c < 0 && c != -1 {
            let value = self.external.c.memory.__errno_location();
            let value_2 = self.external.c.memory.strerror(self.external.c.memory.get(value));
            self.pdftex_fail(c!(b"getc() failed (%s)"), &[value_2.into()]);
        }
        c
    }

    fn xputc(&mut self, c: i32, stream: Ptr<IoFile>) -> i32 {
        let i: i32 = self.external.c.memory.putc(c, stream);
        if i < 0 {
            let value = self.external.c.memory.__errno_location();
            let value_2 = self.external.c.memory.strerror(self.external.c.memory.get(value));
            self.pdftex_fail(c!(b"putc() failed (%s)"), &[value_2.into()]);
        }
        i
    }

    pub(crate) fn extxnoverd(&mut self, x: i32, n: i32, d: i32) -> i32 {
        let mut r: f64 = x as f64 * n as f64 / d as f64;
        if r > 2.2204460492503131E-16 {
            r += 0.5;
        } else {
            r -= 0.5;
        }
        if r >= 2147483647.0 || r <= -2147483647.0 {
            self.pdftex_warn(c!(b"arithmetic: number too big"), &[]);
        }
        r as i32
    }

    pub(crate) fn c_libpdffinish(&mut self) {
        if !self.external.c.fb_array.is_null() {
            self.external.c.memory.free(self.external.c.fb_array.cast::<Void>());
        }
        self.external.c.fb_array = Ptr::null();
        if !self.external.c.char_array.is_null() {
            self.external.c.memory.free(self.external.c.char_array.cast::<Void>());
        }
        self.external.c.char_array = Ptr::null();
        if !self.external.c.job_id_string.is_null() {
            self.external.c.memory.free(self.external.c.job_id_string.cast::<Void>());
        }
        self.external.c.job_id_string = Ptr::null();
        self.fm_free();
        self.t1_free();
        self.enc_free();
        self.img_free();
        self.vf_free();
        self.epdf_free();
        self.ttf_free();
        self.sfd_free();
        self.glyph_unicode_free();
        self.zip_free();
    }

    pub(crate) fn convertStringToPDFString(&mut self, in_: Ptr<i8>, len: i32) -> Ptr<i8> {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(5);
        let out: Ptr<i8> = self.external.c.convertStringToPDFString_pstrbuf;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        i = 0;
        while i < len {
            if (j as u64).wrapping_add(5) as u32 > 1024 {
                self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (438_i32).into()]);
            }
            if (self.external.c.memory.get(in_.at(i)) as u8 as i32) < b'!' as i32 || self.external.c.memory.get(in_.at(i)) as u8 as i32 > b'~' as i32 {
                k = self.external.c.memory.snprintf(buf, 5, c!(b"\\%03o"), &[(self.external.c.memory.get(in_.at(i)) as u8 as u32).into()]);
                if k as u32 >= 5 {
                    self.pdftex_fail(c!(b"snprintf failed: file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (443_i32).into()]);
                }
                let old = j;
                j += 1;
                self.external.c.memory.set(out.at(old), self.external.c.memory.get(buf));
                let old_2 = j;
                j += 1;
                self.external.c.memory.set(out.at(old_2), self.external.c.memory.get(buf.at(1)));
                let old_3 = j;
                j += 1;
                self.external.c.memory.set(out.at(old_3), self.external.c.memory.get(buf.at(2)));
                let old_4 = j;
                j += 1;
                self.external.c.memory.set(out.at(old_4), self.external.c.memory.get(buf.at(3)));
            } else if self.external.c.memory.get(in_.at(i)) as i32 == b'(' as i32 || self.external.c.memory.get(in_.at(i)) as i32 == b')' as i32 {
                let old_5 = j;
                j += 1;
                self.external.c.memory.set(out.at(old_5), b'\\' as i8);
                let old_6 = j;
                j += 1;
                self.external.c.memory.set(out.at(old_6), self.external.c.memory.get(in_.at(i)));
            } else if self.external.c.memory.get(in_.at(i)) as i32 == b'\\' as i32 {
                let old_7 = j;
                j += 1;
                self.external.c.memory.set(out.at(old_7), b'\\' as i8);
                let old_8 = j;
                j += 1;
                self.external.c.memory.set(out.at(old_8), b'\\' as i8);
            } else {
                let old_9 = j;
                j += 1;
                self.external.c.memory.set(out.at(old_9), self.external.c.memory.get(in_.at(i)));
            }
            i += 1;
        }
        self.external.c.memory.set(out.at(j), b'\0' as i8);
        let result = self.external.c.convertStringToPDFString_pstrbuf;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn c_escapestring(&mut self, mut in_: i32) {
        let out: i32 = self.strings.pool_ptr.0;
        let mut ch: u8 = 0;
        while in_ < out {
            if self.strings.pool_ptr.0 + 4 >= POOL_SIZE {
                self.strings.pool_ptr.0 = POOL_SIZE;
                return;
            }
            let old = in_;
            in_ += 1;
            ch = self.strings.str_pool[old as usize];
            if (ch as i32) < b'!' as i32 || ch as i32 > b'~' as i32 {
                let array = std::mem::take(&mut self.strings.str_pool);
                let lent: Ptr<u8> = self.external.c.memory.borrow(array);
                let value = self.external.c.memory.snprintf(lent.at(self.strings.pool_ptr.0).cast::<i8>(), 5, c!(b"\\%.3o"), &[(ch as u32).into()]);
                self.strings.str_pool = self.external.c.memory.give_back(lent);
                let i: i32 = value;
                if i as u32 >= 5 {
                    self.pdftex_fail(c!(b"snprintf failed: file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (491_i32).into()]);
                }
                self.strings.pool_ptr.0 = self.strings.pool_ptr.0 + i;
                continue;
            }
            if ch as i32 == b'(' as i32 || ch as i32 == b')' as i32 || ch as i32 == b'\\' as i32 {
                let old_2 = self.strings.pool_ptr.0;
                self.strings.pool_ptr.0 = old_2 + 1;
                self.strings.str_pool[old_2 as usize] = b'\\';
            }
            let old_3 = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old_3 + 1;
            self.strings.str_pool[old_3 as usize] = ch;
        }
    }

    pub(crate) fn c_escapename(&mut self, mut in_: i32) {
        let out: i32 = self.strings.pool_ptr.0;
        let mut ch: u8 = 0;
        let mut i: i32 = 0;
        while in_ < out {
            if self.strings.pool_ptr.0 + 3 >= POOL_SIZE {
                self.strings.pool_ptr.0 = POOL_SIZE;
                return;
            }
            let old = in_;
            in_ += 1;
            ch = self.strings.str_pool[old as usize];
            if ch as i32 >= 1 && (ch as i32) <= 32 || ch as i32 >= 127 {
                let array = std::mem::take(&mut self.strings.str_pool);
                let lent: Ptr<u8> = self.external.c.memory.borrow(array);
                let value = self.external.c.memory.snprintf(lent.at(self.strings.pool_ptr.0).cast::<i8>(), 4, c!(b"#%.2X"), &[(ch as u32).into()]);
                self.strings.str_pool = self.external.c.memory.give_back(lent);
                i = value;
                if i as u32 >= 4 {
                    self.pdftex_fail(c!(b"snprintf failed: file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (564_i32).into()]);
                }
                self.strings.pool_ptr.0 = self.strings.pool_ptr.0 + i;
                continue;
            }
            match ch as i32 {
                0 => {

                }
                35 | 37 | 40 | 41 | 47 | 60 | 62 | 91 | 93 | 123 | 125 => {
                    let array_2 = std::mem::take(&mut self.strings.str_pool);
                    let lent_2: Ptr<u8> = self.external.c.memory.borrow(array_2);
                    let value_2 = self.external.c.memory.snprintf(lent_2.at(self.strings.pool_ptr.0).cast::<i8>(), 4, c!(b"#%.2X"), &[(ch as u32).into()]);
                    self.strings.str_pool = self.external.c.memory.give_back(lent_2);
                    i = value_2;
                    if i as u32 >= 4 {
                        self.pdftex_fail(c!(b"snprintf failed: file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (586_i32).into()]);
                    }
                    self.strings.pool_ptr.0 = self.strings.pool_ptr.0 + i;
                }
                _ => {
                    let old_2 = self.strings.pool_ptr.0;
                    self.strings.pool_ptr.0 = old_2 + 1;
                    self.strings.str_pool[old_2 as usize] = ch;
                }
            }
        }
    }

    pub(crate) fn c_escapehex(&mut self, mut in_: i32) {
        let out: i32 = self.strings.pool_ptr.0;
        let mut ch: u8 = 0;
        let mut i: i32 = 0;
        while in_ < out {
            if self.strings.pool_ptr.0 + 2 >= POOL_SIZE {
                self.strings.pool_ptr.0 = POOL_SIZE;
                return;
            }
            let old = in_;
            in_ += 1;
            ch = self.strings.str_pool[old as usize];
            let array = std::mem::take(&mut self.strings.str_pool);
            let lent: Ptr<u8> = self.external.c.memory.borrow(array);
            let value = self.external.c.memory.snprintf(lent.at(self.strings.pool_ptr.0).cast::<i8>(), 3, c!(b"%.2X"), &[(ch as u32).into()]);
            self.strings.str_pool = self.external.c.memory.give_back(lent);
            i = value;
            if i as u32 >= 3 {
                self.pdftex_fail(c!(b"snprintf failed: file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (619_i32).into()]);
            }
            self.strings.pool_ptr.0 = self.strings.pool_ptr.0 + 2;
        }
    }

    pub(crate) fn c_unescapehex(&mut self, mut in_: i32) {
        let out: i32 = self.strings.pool_ptr.0;
        let mut ch: u8 = 0;
        let mut a: u8 = 0;
        let mut first: i32 = 1;
        while in_ < out {
            if self.strings.pool_ptr.0 + 1 >= POOL_SIZE {
                self.strings.pool_ptr.0 = POOL_SIZE;
                return;
            }
            let old = in_;
            in_ += 1;
            ch = self.strings.str_pool[old as usize];
            if ch as i32 >= b'0' as i32 && (ch as i32) <= b'9' as i32 {
                ch = (ch as i32 - b'0' as i32) as u8;
            } else if ch as i32 >= b'A' as i32 && (ch as i32) <= b'F' as i32 {
                ch = (ch as i32 - b'7' as i32) as u8;
            } else if ch as i32 >= b'a' as i32 && (ch as i32) <= b'f' as i32 {
                ch = (ch as i32 - b'W' as i32) as u8;
            } else {
                continue;
            }
            if first != 0 {
                a = ((ch as i32) << 4) as u8;
                first = 0;
                continue;
            }
            let old_2 = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old_2 + 1;
            self.strings.str_pool[old_2 as usize] = (a as i32 + ch as i32) as u8;
            first = 1;
        }
        if first == 0 {
            let old_3 = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old_3 + 1;
            self.strings.str_pool[old_3 as usize] = a;
        }
    }

    pub(crate) fn printID(&mut self, filename: i32) {
        let frame = self.external.c.memory.enter();
        let state = self.external.c.memory.local::<Md5StateS>(1);
        let digest = self.external.c.memory.local::<u8>(16);
        let id = self.external.c.memory.local::<i8>(64);
        let mut file_name: Ptr<i8> = Ptr::null();
        self.md5_init(state);
        self.initstarttime();
        let value = self.external.c.memory.strlen(self.external.start_time) as i32;
        self.md5_append(state, self.external.start_time.cast::<u8>(), value);
        file_name = self.makecstring(filename);
        let value_2 = self.external.c.memory.strlen(file_name) as i32;
        self.md5_append(state, file_name.cast::<u8>(), value_2);
        self.md5_finish(state, digest);
        self.convertStringToHexString(digest.cast::<i8>(), id, 16);
        self.pdf_printf(c!(b"/ID [<%s> <%s>]"), &[id.into(), id.into()]);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn printIDalt(&mut self, toks: i32) {
        let frame = self.external.c.memory.enter();
        let state = self.external.c.memory.local::<Md5StateS>(1);
        let digest = self.external.c.memory.local::<u8>(16);
        let id = self.external.c.memory.local::<i8>(64);
        let value = across(self.tokens_to_string(Pointer(toks))).0;
        let s: Ptr<i8> = self.makecstring(value);
        self.strings.flush_str(StrNumber(self.pdf_fonts.last_tokens_string.0));
        if self.external.c.memory.strlen(s) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        self.md5_init(state);
        let value_2 = self.external.c.memory.strlen(s) as i32;
        self.md5_append(state, s.cast::<u8>(), value_2);
        self.md5_finish(state, digest);
        self.convertStringToHexString(digest.cast::<i8>(), id, 16);
        self.pdf_printf(c!(b"/ID [<%s> <%s>]"), &[id.into(), id.into()]);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn printcreationdate(&mut self) {
        self.initstarttime();
        self.pdf_printf(c!(b"/CreationDate (%s)\n"), &[self.external.start_time.into()]);
    }

    pub(crate) fn printmoddate(&mut self) {
        self.initstarttime();
        self.pdf_printf(c!(b"/ModDate (%s)\n"), &[self.external.start_time.into()]);
    }

    pub(crate) fn c_matchstrings(&mut self, s: i32, t: i32, subcount: i32, icase: i32) {
        let frame = self.external.c.memory.enter();
        let preg = self.external.c.memory.local::<RegexT>(1);
        let mut cflags: i32 = 1;
        let eflags: i32 = 0;
        let mut ret: i32 = 0;
        let mut str: Ptr<i8> = Ptr::null();
        if icase != 0 {
            cflags |= 2;
        }
        if self.strings.pool_ptr.0 + 10 >= POOL_SIZE {
            self.strings.pool_ptr.0 = POOL_SIZE;
            self.external.c.memory.leave(frame);
            return;
        }
        str = self.makecstring(s);
        ret = self.regcomp(preg, str, cflags);
        if ret != 0 {
            let size: u64 = self.regerror(ret, preg, Ptr::null(), 0);
            str = self.external.c.memory.xmalloc(size.wrapping_mul(1)).cast::<i8>();
            self.regerror(ret, preg, str, size);
            self.pdftex_warn(c!(b"%s%s"), &[c!(b"\\pdfmatch: ").into(), str.into()]);
            if !str.is_null() {
                self.external.c.memory.free(str.cast::<Void>());
            }
            str = Ptr::null();
            let old = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old + 1;
            self.strings.str_pool[old as usize] = b'-';
            let old_2 = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old_2 + 1;
            self.strings.str_pool[old_2 as usize] = b'1';
        } else {
            str = self.makecstring(t);
            self.external.c.sub_match_count = if subcount < 0 { 10 } else { subcount };
            if !self.external.c.pmatch.is_null() {
                self.external.c.memory.free(self.external.c.pmatch.cast::<Void>());
            }
            self.external.c.pmatch = Ptr::null();
            if self.external.c.sub_match_count > 0 {
                self.external.c.pmatch = self.external.c.memory.xmalloc((self.external.c.sub_match_count as u64).wrapping_mul(8)).cast::<RegmatchT>();
            }
            ret = self.regexec(preg, str, self.external.c.sub_match_count as u64, self.external.c.pmatch, eflags);
            if !self.external.c.match_string.is_null() {
                self.external.c.memory.free(self.external.c.match_string.cast::<Void>());
            }
            self.external.c.match_string = Ptr::null();
            self.external.c.match_string = self.external.c.memory.xstrdup(str);
            self.external.c.last_match_succeeded = i32::from(ret == 0);
            let old_3 = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old_3 + 1;
            self.strings.str_pool[old_3 as usize] = (if ret == 0 { b'1' as i32 } else { b'0' as i32 }) as u8;
        }
        self.regfree(preg);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn c_getmatch(&mut self, i: i32) {
        let mut size: i32 = 0;
        let mut len: i32 = 0;
        let found: i32 = i32::from(i >= 0 && i < self.external.c.sub_match_count && !self.external.c.match_string.is_null() && self.external.c.last_match_succeeded != 0 && self.external.c.memory.get(self.external.c.pmatch.at(i).rm_so()) >= 0 && self.external.c.memory.get(self.external.c.pmatch.at(i).rm_eo()) >= self.external.c.memory.get(self.external.c.pmatch.at(i).rm_so()));
        if found != 0 {
            len = self.external.c.memory.get(self.external.c.pmatch.at(i).rm_eo()) - self.external.c.memory.get(self.external.c.pmatch.at(i).rm_so());
            size = 20 + len;
        } else {
            size = 4;
        }
        if self.strings.pool_ptr.0 + size >= POOL_SIZE {
            self.strings.pool_ptr.0 = POOL_SIZE;
            return;
        }
        if found != 0 {
            let array = std::mem::take(&mut self.strings.str_pool);
            let lent: Ptr<u8> = self.external.c.memory.borrow(array);
            let value = self.external.c.memory.snprintf(lent.at(self.strings.pool_ptr.0).cast::<i8>(), 20, c!(b"%d"), &[self.external.c.memory.get(self.external.c.pmatch.at(i).rm_so()).into()]);
            self.strings.str_pool = self.external.c.memory.give_back(lent);
            let j: i32 = value;
            if j as u32 >= 20 {
                self.pdftex_fail(c!(b"snprintf failed: file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/utils.c").into(), (891_i32).into()]);
            }
            self.strings.pool_ptr.0 = self.strings.pool_ptr.0 + j;
            let old = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old + 1;
            self.strings.str_pool[old as usize] = b'-';
            let old_2 = self.strings.pool_ptr.0;
            self.strings.pool_ptr.0 = old_2 + 1;
            self.strings.str_pool[old_2 as usize] = b'>';
            let array_2 = std::mem::take(&mut self.strings.str_pool);
            let lent_2: Ptr<u8> = self.external.c.memory.borrow(array_2);
            self.external.c.memory.bcopy(self.external.c.match_string.at(self.external.c.memory.get(self.external.c.pmatch.at(i).rm_so())).cast::<Void>(), lent_2.at(self.strings.pool_ptr.0).cast::<Void>(), len as u64);
            self.strings.str_pool = self.external.c.memory.give_back(lent_2);
            self.strings.pool_ptr.0 = self.strings.pool_ptr.0 + len;
            return;
        }
        let old_3 = self.strings.pool_ptr.0;
        self.strings.pool_ptr.0 = old_3 + 1;
        self.strings.str_pool[old_3 as usize] = b'-';
        let old_4 = self.strings.pool_ptr.0;
        self.strings.pool_ptr.0 = old_4 + 1;
        self.strings.str_pool[old_4 as usize] = b'1';
        let old_5 = self.strings.pool_ptr.0;
        self.strings.pool_ptr.0 = old_5 + 1;
        self.strings.str_pool[old_5 as usize] = b'-';
        let old_6 = self.strings.pool_ptr.0;
        self.strings.pool_ptr.0 = old_6 + 1;
        self.strings.str_pool[old_6 as usize] = b'>';
    }

    pub(crate) fn stripzeros(&mut self, a: Ptr<i8>) -> Ptr<i8> {
        let mut s: u32 = 0;
        let mut t: u32 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        let mut q: Ptr<i8> = Ptr::null();
        let mut r: Ptr<i8> = Ptr::null();
        r = a;
        q = r;
        p = q;
        while self.external.c.memory.get(p) as i32 != b'\0' as i32 {
            match s {
                0 => {
                    if self.external.c.memory.get(p) as i32 >= b'0' as i32 && (self.external.c.memory.get(p) as i32) <= b'9' as i32 {
                        s = 2;
                    } else if self.external.c.memory.get(p) as i32 == b'.' as i32 {
                        s = 4;
                    }
                }
                1 => {
                    if self.external.c.memory.get(p) as i32 != b'.' as i32 && ((self.external.c.memory.get(p) as i32) < b'0' as i32 || self.external.c.memory.get(p) as i32 > b'9' as i32) {
                        s = 0;
                    }
                }
                2 => {
                    if self.external.c.memory.get(p) as i32 == b'.' as i32 {
                        s = 3;
                    } else if (self.external.c.memory.get(p) as i32) < b'0' as i32 || self.external.c.memory.get(p) as i32 > b'9' as i32 {
                        s = 0;
                    }
                }
                3 | 4 => {
                    if self.external.c.memory.get(p) as i32 >= b'0' as i32 && (self.external.c.memory.get(p) as i32) <= b'9' as i32 {
                        s = 5;
                    } else if self.external.c.memory.get(p) as i32 == b'.' as i32 {
                        s = 1;
                    } else {
                        s = 0;
                    }
                }
                5 => {
                    if self.external.c.memory.get(p) as i32 == b'.' as i32 {
                        s = 1;
                    } else if (self.external.c.memory.get(p) as i32) < b'0' as i32 || self.external.c.memory.get(p) as i32 > b'9' as i32 {
                        s = 0;
                    }
                }
                _ => {

                }
            }
            match s {
                3 => {
                    r = q;
                }
                4 => {
                    r = q.at(1);
                }
                5 => {
                    if self.external.c.memory.get(p) as i32 > b'0' as i32 {
                        r = q.at(1);
                    }
                }
                0 => {
                    if (t == 5 || t == 3) && r != a {
                        let old = r;
                        r = old.at(-1);
                        q = old;
                        if self.external.c.memory.get(r) as i32 == b'.' as i32 {
                            self.external.c.memory.set(r, b'0' as i8);
                        }
                        r = a;
                    }
                }
                _ => {

                }
            }
            let old_2 = p;
            p = old_2.at(1);
            let old_3 = q;
            q = old_3.at(1);
            self.external.c.memory.set(old_3, self.external.c.memory.get(old_2));
            t = s;
        }
        self.external.c.memory.set(q, b'\0' as i8);
        a
    }

    fn initversionstring(&mut self, versions: Ptr<Ptr<i8>>) {
        let fmt: Ptr<i8> = c!(b"Compiled with libpng %s; using libpng %s\nCompiled with zlib %s; using zlib %s\nCompiled with %s version %s\n");
        let value = self.png_get_header_ver(Ptr::null());
        let value_2 = self.zlibVersion();
        let len: u64 = self.external.c.memory.strlen(fmt).wrapping_add(self.external.c.memory.strlen(c!(b"1.6.39"))).wrapping_add(self.external.c.memory.strlen(value)).wrapping_add(self.external.c.memory.strlen(c!(b"1.2.13"))).wrapping_add(self.external.c.memory.strlen(value_2)).wrapping_add(self.external.c.memory.strlen(c!(b"xpdf"))).wrapping_add(self.external.c.memory.strlen(c!(b"4.04"))).wrapping_add(1);
        let value_3 = self.external.c.memory.xmalloc(len).cast::<i8>();
        self.external.c.memory.set(versions, value_3);
        let value_4 = self.png_get_header_ver(Ptr::null());
        let value_5 = self.zlibVersion();
        self.external.c.memory.sprintf(self.external.c.memory.get(versions), fmt, &[c!(b"1.6.39").into(), value_4.into(), c!(b"1.2.13").into(), value_5.into(), c!(b"xpdf").into(), c!(b"4.04").into()]);
    }

    fn colstacks_first_init(&mut self) {
        self.external.c.colstacks_size = 8;
        self.external.c.colstacks = self.external.c.memory.xmalloc((self.external.c.colstacks_size as u64).wrapping_mul(64)).cast::<ColstackType>();
        self.external.c.colstacks_used = 1;
        self.external.c.memory.set(self.external.c.colstacks.page_stack(), Ptr::null());
        self.external.c.memory.set(self.external.c.colstacks.form_stack(), Ptr::null());
        self.external.c.memory.set(self.external.c.colstacks.page_size(), 0);
        self.external.c.memory.set(self.external.c.colstacks.form_size(), 0);
        self.external.c.memory.set(self.external.c.colstacks.page_used(), 0);
        self.external.c.memory.set(self.external.c.colstacks.form_used(), 0);
        let value = self.external.c.memory.xstrdup(c!(b"0 g 0 G"));
        self.external.c.memory.set(self.external.c.colstacks.page_current(), value);
        let value_2 = self.external.c.memory.xstrdup(c!(b"0 g 0 G"));
        self.external.c.memory.set(self.external.c.colstacks.form_current(), value_2);
        let value_3 = self.external.c.memory.xstrdup(c!(b"0 g 0 G"));
        self.external.c.memory.set(self.external.c.colstacks.form_init(), value_3);
        self.external.c.memory.set(self.external.c.colstacks.literal_mode(), 2);
        self.external.c.memory.set(self.external.c.colstacks.page_start(), 1);
    }

    pub(crate) fn c_colorstackused(&mut self) -> i32 {
        if self.external.c.colstacks_size == 0 {
            self.colstacks_first_init();
        }
        self.external.c.colstacks_used
    }

    pub(crate) fn c_newcolorstack(&mut self, s: i32, literal_mode: i32, page_start: i32) -> i32 {
        let mut colstack: Ptr<ColstackType> = Ptr::null();
        let mut colstack_num: i32 = 0;
        let mut str: Ptr<i8> = Ptr::null();
        if self.external.c.colstacks_size == 0 {
            self.colstacks_first_init();
        }
        if self.external.c.colstacks_used == 32768 {
            return -1;
        }
        if self.external.c.colstacks_used == self.external.c.colstacks_size {
            self.external.c.colstacks_size += 8;
            self.external.c.colstacks = self.external.c.memory.xrealloc(self.external.c.colstacks.cast::<Void>(), (self.external.c.colstacks_size as u64).wrapping_mul(64)).cast::<ColstackType>();
        }
        let old = self.external.c.colstacks_used;
        self.external.c.colstacks_used += 1;
        colstack_num = old;
        colstack = self.external.c.colstacks.at(colstack_num);
        self.external.c.memory.set(colstack.page_stack(), Ptr::null());
        self.external.c.memory.set(colstack.form_stack(), Ptr::null());
        self.external.c.memory.set(colstack.page_size(), 0);
        self.external.c.memory.set(colstack.page_used(), 0);
        self.external.c.memory.set(colstack.form_size(), 0);
        self.external.c.memory.set(colstack.form_used(), 0);
        self.external.c.memory.set(colstack.literal_mode(), literal_mode);
        self.external.c.memory.set(colstack.page_start(), page_start);
        str = self.makecstring(s);
        if self.external.c.memory.get(str) as i32 == 0 {
            self.external.c.memory.set(colstack.page_current(), Ptr::null());
            self.external.c.memory.set(colstack.form_current(), Ptr::null());
            self.external.c.memory.set(colstack.form_init(), Ptr::null());
        } else {
            let value = self.external.c.memory.xstrdup(str);
            self.external.c.memory.set(colstack.page_current(), value);
            let value_2 = self.external.c.memory.xstrdup(str);
            self.external.c.memory.set(colstack.form_current(), value_2);
            let value_3 = self.external.c.memory.xstrdup(str);
            self.external.c.memory.set(colstack.form_init(), value_3);
        }
        colstack_num
    }

    fn put_cstring_on_strpool(&mut self, start: i32, str: Ptr<i8>) {
        let mut len: u64 = 0;
        if str.is_null() || self.external.c.memory.get(str) as i32 == 0 {
            return;
        }
        len = self.external.c.memory.strlen(str);
        self.strings.pool_ptr.0 = (start as u64).wrapping_add(len) as i32;
        if self.strings.pool_ptr.0 >= POOL_SIZE {
            self.strings.pool_ptr.0 = POOL_SIZE;
            return;
        }
        let array = std::mem::take(&mut self.strings.str_pool);
        let lent: Ptr<u8> = self.external.c.memory.borrow(array);
        self.external.c.memory.bcopy(str.cast::<Void>(), lent.at(start).cast::<Void>(), len);
        self.strings.str_pool = self.external.c.memory.give_back(lent);
    }

    pub(crate) fn c_colorstackset(&mut self, colstack_no: i32, s: i32) -> i32 {
        let colstack: Ptr<ColstackType> = self.external.c.colstacks.at(colstack_no);
        if self.external.c.page_mode != 0 {
            if !self.external.c.memory.get(colstack.page_current()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(colstack.page_current()).cast::<Void>());
            }
            self.external.c.memory.set(colstack.page_current(), Ptr::null());
            let value = self.makecstring(s);
            let value_2 = self.external.c.memory.xstrdup(value);
            self.external.c.memory.set(colstack.page_current(), value_2);
        } else {
            if !self.external.c.memory.get(colstack.form_current()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(colstack.form_current()).cast::<Void>());
            }
            self.external.c.memory.set(colstack.form_current(), Ptr::null());
            let value_3 = self.makecstring(s);
            let value_4 = self.external.c.memory.xstrdup(value_3);
            self.external.c.memory.set(colstack.form_current(), value_4);
        }
        self.external.c.memory.get(colstack.literal_mode())
    }

    pub(crate) fn c_colorstackcurrent(&mut self, colstack_no: i32) -> i32 {
        let colstack: Ptr<ColstackType> = self.external.c.colstacks.at(colstack_no);
        if self.external.c.page_mode != 0 {
            self.put_cstring_on_strpool(self.strings.pool_ptr.0, self.external.c.memory.get(colstack.page_current()));
        } else {
            self.put_cstring_on_strpool(self.strings.pool_ptr.0, self.external.c.memory.get(colstack.form_current()));
        }
        self.external.c.memory.get(colstack.literal_mode())
    }

    pub(crate) fn c_colorstackpush(&mut self, colstack_no: i32, s: i32) -> i32 {
        let colstack: Ptr<ColstackType> = self.external.c.colstacks.at(colstack_no);
        let mut str: Ptr<i8> = Ptr::null();
        if self.external.c.page_mode != 0 {
            if self.external.c.memory.get(colstack.page_used()) == self.external.c.memory.get(colstack.page_size()) {
                self.external.c.memory.set(colstack.page_size(), self.external.c.memory.get(colstack.page_size()) + 8);
                let value = self.external.c.memory.xrealloc(self.external.c.memory.get(colstack.page_stack()).cast::<Void>(), (self.external.c.memory.get(colstack.page_size()) as u64).wrapping_mul(8)).cast::<Ptr<i8>>();
                self.external.c.memory.set(colstack.page_stack(), value);
            }
            let old = self.external.c.memory.get(colstack.page_used());
            self.external.c.memory.set(colstack.page_used(), old + 1);
            self.external.c.memory.set(self.external.c.memory.get(colstack.page_stack()).at(old), self.external.c.memory.get(colstack.page_current()));
            str = self.makecstring(s);
            if self.external.c.memory.get(str) as i32 == 0 {
                self.external.c.memory.set(colstack.page_current(), Ptr::null());
            } else {
                let value_2 = self.external.c.memory.xstrdup(str);
                self.external.c.memory.set(colstack.page_current(), value_2);
            }
        } else {
            if self.external.c.memory.get(colstack.form_used()) == self.external.c.memory.get(colstack.form_size()) {
                self.external.c.memory.set(colstack.form_size(), self.external.c.memory.get(colstack.form_size()) + 8);
                let value_3 = self.external.c.memory.xrealloc(self.external.c.memory.get(colstack.form_stack()).cast::<Void>(), (self.external.c.memory.get(colstack.form_size()) as u64).wrapping_mul(8)).cast::<Ptr<i8>>();
                self.external.c.memory.set(colstack.form_stack(), value_3);
            }
            let old_2 = self.external.c.memory.get(colstack.form_used());
            self.external.c.memory.set(colstack.form_used(), old_2 + 1);
            self.external.c.memory.set(self.external.c.memory.get(colstack.form_stack()).at(old_2), self.external.c.memory.get(colstack.form_current()));
            str = self.makecstring(s);
            if self.external.c.memory.get(str) as i32 == 0 {
                self.external.c.memory.set(colstack.form_current(), Ptr::null());
            } else {
                let value_4 = self.external.c.memory.xstrdup(str);
                self.external.c.memory.set(colstack.form_current(), value_4);
            }
        }
        self.external.c.memory.get(colstack.literal_mode())
    }

    pub(crate) fn c_colorstackpop(&mut self, colstack_no: i32) -> i32 {
        let colstack: Ptr<ColstackType> = self.external.c.colstacks.at(colstack_no);
        if self.external.c.page_mode != 0 {
            if self.external.c.memory.get(colstack.page_used()) == 0 {
                self.pdftex_warn(c!(b"pop empty color page stack %u"), &[(colstack_no as u32).into()]);
                return self.external.c.memory.get(colstack.literal_mode());
            }
            if !self.external.c.memory.get(colstack.page_current()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(colstack.page_current()).cast::<Void>());
            }
            self.external.c.memory.set(colstack.page_current(), Ptr::null());
            self.external.c.memory.set(colstack.page_used(), self.external.c.memory.get(colstack.page_used()) - 1);
            self.external.c.memory.set(colstack.page_current(), self.external.c.memory.get(self.external.c.memory.get(colstack.page_stack()).at(self.external.c.memory.get(colstack.page_used()))));
            self.put_cstring_on_strpool(self.strings.pool_ptr.0, self.external.c.memory.get(colstack.page_current()));
        } else {
            if self.external.c.memory.get(colstack.form_used()) == 0 {
                self.pdftex_warn(c!(b"pop empty color form stack %u"), &[(colstack_no as u32).into()]);
                return self.external.c.memory.get(colstack.literal_mode());
            }
            if !self.external.c.memory.get(colstack.form_current()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(colstack.form_current()).cast::<Void>());
            }
            self.external.c.memory.set(colstack.form_current(), Ptr::null());
            self.external.c.memory.set(colstack.form_used(), self.external.c.memory.get(colstack.form_used()) - 1);
            self.external.c.memory.set(colstack.form_current(), self.external.c.memory.get(self.external.c.memory.get(colstack.form_stack()).at(self.external.c.memory.get(colstack.form_used()))));
            self.put_cstring_on_strpool(self.strings.pool_ptr.0, self.external.c.memory.get(colstack.form_current()));
        }
        self.external.c.memory.get(colstack.literal_mode())
    }

    fn colorstackpagestart(&mut self) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut colstack: Ptr<ColstackType> = Ptr::null();
        if self.external.c.page_mode != 0 {
            return;
        }
        i = 0;
        while i < self.external.c.colstacks_used {
            colstack = self.external.c.colstacks.at(i);
            j = 0;
            while j < self.external.c.memory.get(colstack.form_used()) {
                if !self.external.c.memory.get(self.external.c.memory.get(colstack.form_stack()).at(j)).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(self.external.c.memory.get(colstack.form_stack()).at(j)).cast::<Void>());
                }
                self.external.c.memory.set(self.external.c.memory.get(colstack.form_stack()).at(j), Ptr::null());
                j += 1;
            }
            self.external.c.memory.set(colstack.form_used(), 0);
            if !self.external.c.memory.get(colstack.form_current()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(colstack.form_current()).cast::<Void>());
            }
            self.external.c.memory.set(colstack.form_current(), Ptr::null());
            if self.external.c.memory.get(colstack.form_init()).is_null() {
                self.external.c.memory.set(colstack.form_current(), Ptr::null());
            } else {
                let value = self.external.c.memory.xstrdup(self.external.c.memory.get(colstack.form_init()));
                self.external.c.memory.set(colstack.form_current(), value);
            }
            i += 1;
        }
    }

    pub(crate) fn c_colorstackskippagestart(&mut self, colstack_no: i32) -> i32 {
        let colstack: Ptr<ColstackType> = self.external.c.colstacks.at(colstack_no);
        if self.external.c.memory.get(colstack.page_start()) == 0 {
            return 1;
        }
        if self.external.c.memory.get(colstack.page_current()).is_null() {
            return 0;
        }
        if self.external.c.memory.strcmp(c!(b"0 g 0 G"), self.external.c.memory.get(colstack.page_current())) == 0 {
            return 2;
        }
        0
    }

    pub(crate) fn c_matrixused(&mut self) -> i32 {
        i32::from(self.external.c.matrix_stack_used > 0)
    }

    fn matrix_stack_room(&mut self) {
        let mut new_stack: Ptr<MatrixEntry> = Ptr::null();
        if self.external.c.matrix_stack_used >= self.external.c.matrix_stack_size {
            self.external.c.matrix_stack_size += 8;
            new_stack = self.external.c.memory.xmalloc((self.external.c.matrix_stack_size as u64).wrapping_mul(48)).cast::<MatrixEntry>();
            self.external.c.memory.bcopy(self.external.c.matrix_stack.cast::<Void>(), new_stack.cast::<Void>(), (self.external.c.matrix_stack_used as u64).wrapping_mul(48));
            if !self.external.c.matrix_stack.is_null() {
                self.external.c.memory.free(self.external.c.matrix_stack.cast::<Void>());
            }
            self.external.c.matrix_stack = Ptr::null();
            self.external.c.matrix_stack = new_stack;
        }
    }

    pub(crate) fn c_checkpdfsave(&mut self, cur_h: i32, cur_v: i32) {
        let mut new_stack: Ptr<PosEntry> = Ptr::null();
        if self.external.c.pos_stack_used >= self.external.c.pos_stack_size {
            self.external.c.pos_stack_size += 8;
            new_stack = self.external.c.memory.xmalloc((self.external.c.pos_stack_size as u64).wrapping_mul(12)).cast::<PosEntry>();
            self.external.c.memory.bcopy(self.external.c.pos_stack.cast::<Void>(), new_stack.cast::<Void>(), (self.external.c.pos_stack_used as u64).wrapping_mul(12));
            if !self.external.c.pos_stack.is_null() {
                self.external.c.memory.free(self.external.c.pos_stack.cast::<Void>());
            }
            self.external.c.pos_stack = Ptr::null();
            self.external.c.pos_stack = new_stack;
        }
        self.external.c.memory.set(self.external.c.pos_stack.at(self.external.c.pos_stack_used).pos_h(), cur_h);
        self.external.c.memory.set(self.external.c.pos_stack.at(self.external.c.pos_stack_used).pos_v(), cur_v);
        if self.external.c.page_mode != 0 {
            self.external.c.memory.set(self.external.c.pos_stack.at(self.external.c.pos_stack_used).matrix_stack(), self.external.c.matrix_stack_used);
        }
        self.external.c.pos_stack_used += 1;
    }

    pub(crate) fn c_checkpdfrestore(&mut self, cur_h: i32, cur_v: i32) {
        let mut diff_h: i32 = 0;
        let mut diff_v: i32 = 0;
        if self.external.c.pos_stack_used == 0 {
            self.pdftex_warn(c!(b"%s"), &[c!(b"\\pdfrestore: missing \\pdfsave").into()]);
            return;
        }
        self.external.c.pos_stack_used -= 1;
        diff_h = cur_h - self.external.c.memory.get(self.external.c.pos_stack.at(self.external.c.pos_stack_used).pos_h());
        diff_v = cur_v - self.external.c.memory.get(self.external.c.pos_stack.at(self.external.c.pos_stack_used).pos_v());
        if diff_h != 0 || diff_v != 0 {
            self.pdftex_warn(c!(b"Misplaced \\pdfrestore by (%usp, %usp)"), &[diff_h.into(), diff_v.into()]);
        }
        if self.external.c.page_mode != 0 {
            self.external.c.matrix_stack_used = self.external.c.memory.get(self.external.c.pos_stack.at(self.external.c.pos_stack_used).matrix_stack());
        }
    }

    pub(crate) fn c_pdfshipoutbegin(&mut self, shipping_page: i32) {
        self.external.c.pos_stack_used = 0;
        self.external.c.page_mode = shipping_page;
        if shipping_page != 0 {
            self.colorstackpagestart();
        }
    }

    pub(crate) fn c_pdfshipoutend(&mut self, shipping_page: i32) {
        if self.external.c.pos_stack_used > 0 {
            self.pdftex_fail(c!(b"%u unmatched \\pdfsave after %s shipout"), &[(self.external.c.pos_stack_used as u32).into(), (if shipping_page != 0 { c!(b"page") } else { c!(b"form") }).into()]);
        }
    }

    pub(crate) fn c_pdfsetmatrix(&mut self, in_: i32, cur_h: i32, cur_v: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let x = self.external.c.memory.local::<MatrixEntry>(1);
        let dummy = self.external.c.memory.local::<i8>(1);
        let mut y: Ptr<MatrixEntry> = Ptr::null();
        let mut z: Ptr<MatrixEntry> = Ptr::null();
        if self.external.c.page_mode != 0 {
            let array = std::mem::take(&mut self.strings.str_pool);
            let lent: Ptr<u8> = self.external.c.memory.borrow(array);
            let value = self.external.c.memory.sscanf(lent.at(in_).cast::<i8>(), c!(b" %lf %lf %lf %lf %c"), &[x.a().into(), x.b().into(), x.c().into(), x.d().into(), dummy.into()]);
            self.strings.str_pool = self.external.c.memory.give_back(lent);
            if value != 4 {
                self.external.c.memory.leave(frame);
                return 0;
            }
            self.external.c.memory.set(x.e(), cur_h as f64 * (1.0 - self.external.c.memory.get(x.a())) - cur_v as f64 * self.external.c.memory.get(x.c()));
            self.external.c.memory.set(x.f(), cur_v as f64 * (1.0 - self.external.c.memory.get(x.d())) - cur_h as f64 * self.external.c.memory.get(x.b()));
            self.matrix_stack_room();
            z = self.external.c.matrix_stack.at(self.external.c.matrix_stack_used);
            if self.external.c.matrix_stack_used > 0 {
                y = self.external.c.matrix_stack.at(self.external.c.matrix_stack_used - 1);
                self.external.c.memory.set(z.a(), self.external.c.memory.get(x.a()) * self.external.c.memory.get(y.a()) + self.external.c.memory.get(x.b()) * self.external.c.memory.get(y.c()));
                self.external.c.memory.set(z.b(), self.external.c.memory.get(x.a()) * self.external.c.memory.get(y.b()) + self.external.c.memory.get(x.b()) * self.external.c.memory.get(y.d()));
                self.external.c.memory.set(z.c(), self.external.c.memory.get(x.c()) * self.external.c.memory.get(y.a()) + self.external.c.memory.get(x.d()) * self.external.c.memory.get(y.c()));
                self.external.c.memory.set(z.d(), self.external.c.memory.get(x.c()) * self.external.c.memory.get(y.b()) + self.external.c.memory.get(x.d()) * self.external.c.memory.get(y.d()));
                self.external.c.memory.set(z.e(), self.external.c.memory.get(x.e()) * self.external.c.memory.get(y.a()) + self.external.c.memory.get(x.f()) * self.external.c.memory.get(y.c()) + self.external.c.memory.get(y.e()));
                self.external.c.memory.set(z.f(), self.external.c.memory.get(x.e()) * self.external.c.memory.get(y.b()) + self.external.c.memory.get(x.f()) * self.external.c.memory.get(y.d()) + self.external.c.memory.get(y.f()));
            } else {
                self.external.c.memory.set(z.a(), self.external.c.memory.get(x.a()));
                self.external.c.memory.set(z.b(), self.external.c.memory.get(x.b()));
                self.external.c.memory.set(z.c(), self.external.c.memory.get(x.c()));
                self.external.c.memory.set(z.d(), self.external.c.memory.get(x.d()));
                self.external.c.memory.set(z.e(), self.external.c.memory.get(x.e()));
                self.external.c.memory.set(z.f(), self.external.c.memory.get(x.f()));
            }
            self.external.c.matrix_stack_used += 1;
        }
        self.external.c.memory.leave(frame);
        1
    }

    pub(crate) fn c_getllx(&mut self) -> i32 {
        self.external.c.memory.get(self.external.c.ret_llx)
    }

    pub(crate) fn c_getlly(&mut self) -> i32 {
        self.external.c.memory.get(self.external.c.ret_lly)
    }

    pub(crate) fn c_geturx(&mut self) -> i32 {
        self.external.c.ret_urx
    }

    pub(crate) fn c_getury(&mut self) -> i32 {
        self.external.c.ret_ury
    }

    fn do_matrixtransform(&mut self, x: i32, y: i32, retx: Ptr<i32>, rety: Ptr<i32>) {
        let m: Ptr<MatrixEntry> = self.external.c.matrix_stack.at(self.external.c.matrix_stack_used - 1);
        let x_old: f64 = x as f64;
        let y_old: f64 = y as f64;
        let x_new: f64 = x_old * self.external.c.memory.get(m.a()) + y_old * self.external.c.memory.get(m.c()) + self.external.c.memory.get(m.e());
        let y_new: f64 = x_old * self.external.c.memory.get(m.b()) + y_old * self.external.c.memory.get(m.d()) + self.external.c.memory.get(m.f());
        self.external.c.memory.set(retx, (if x_new > 0.0 { x_new + 0.5 } else { x_new - 0.5 }) as i32);
        self.external.c.memory.set(rety, (if y_new > 0.0 { y_new + 0.5 } else { y_new - 0.5 }) as i32);
    }

    pub(crate) fn c_matrixtransformrect(&mut self, llx: i32, lly: i32, urx: i32, ury: i32) {
        let frame = self.external.c.memory.enter();
        let x1 = self.external.c.memory.local::<i32>(1);
        let x2 = self.external.c.memory.local::<i32>(1);
        let x3 = self.external.c.memory.local::<i32>(1);
        let x4 = self.external.c.memory.local::<i32>(1);
        let y1 = self.external.c.memory.local::<i32>(1);
        let y2 = self.external.c.memory.local::<i32>(1);
        let y3 = self.external.c.memory.local::<i32>(1);
        let y4 = self.external.c.memory.local::<i32>(1);
        if self.external.c.page_mode != 0 && self.external.c.matrix_stack_used > 0 {
            self.external.c.last_llx = llx;
            self.external.c.last_lly = lly;
            self.external.c.last_urx = urx;
            self.external.c.last_ury = ury;
            self.do_matrixtransform(llx, lly, x1, y1);
            self.do_matrixtransform(llx, ury, x2, y2);
            self.do_matrixtransform(urx, lly, x3, y3);
            self.do_matrixtransform(urx, ury, x4, y4);
            self.external.c.memory.set(self.external.c.ret_llx, if (if self.external.c.memory.get(x1) < self.external.c.memory.get(x2) { self.external.c.memory.get(x1) } else { self.external.c.memory.get(x2) }) < (if self.external.c.memory.get(x3) < self.external.c.memory.get(x4) { self.external.c.memory.get(x3) } else { self.external.c.memory.get(x4) }) { if self.external.c.memory.get(x1) < self.external.c.memory.get(x2) { self.external.c.memory.get(x1) } else { self.external.c.memory.get(x2) } } else { if self.external.c.memory.get(x3) < self.external.c.memory.get(x4) { self.external.c.memory.get(x3) } else { self.external.c.memory.get(x4) } });
            self.external.c.memory.set(self.external.c.ret_lly, if (if self.external.c.memory.get(y1) < self.external.c.memory.get(y2) { self.external.c.memory.get(y1) } else { self.external.c.memory.get(y2) }) < (if self.external.c.memory.get(y3) < self.external.c.memory.get(y4) { self.external.c.memory.get(y3) } else { self.external.c.memory.get(y4) }) { if self.external.c.memory.get(y1) < self.external.c.memory.get(y2) { self.external.c.memory.get(y1) } else { self.external.c.memory.get(y2) } } else { if self.external.c.memory.get(y3) < self.external.c.memory.get(y4) { self.external.c.memory.get(y3) } else { self.external.c.memory.get(y4) } });
            self.external.c.ret_urx = if (if self.external.c.memory.get(x1) > self.external.c.memory.get(x2) { self.external.c.memory.get(x1) } else { self.external.c.memory.get(x2) }) > (if self.external.c.memory.get(x3) > self.external.c.memory.get(x4) { self.external.c.memory.get(x3) } else { self.external.c.memory.get(x4) }) { if self.external.c.memory.get(x1) > self.external.c.memory.get(x2) { self.external.c.memory.get(x1) } else { self.external.c.memory.get(x2) } } else { if self.external.c.memory.get(x3) > self.external.c.memory.get(x4) { self.external.c.memory.get(x3) } else { self.external.c.memory.get(x4) } };
            self.external.c.ret_ury = if (if self.external.c.memory.get(y1) > self.external.c.memory.get(y2) { self.external.c.memory.get(y1) } else { self.external.c.memory.get(y2) }) > (if self.external.c.memory.get(y3) > self.external.c.memory.get(y4) { self.external.c.memory.get(y3) } else { self.external.c.memory.get(y4) }) { if self.external.c.memory.get(y1) > self.external.c.memory.get(y2) { self.external.c.memory.get(y1) } else { self.external.c.memory.get(y2) } } else { if self.external.c.memory.get(y3) > self.external.c.memory.get(y4) { self.external.c.memory.get(y3) } else { self.external.c.memory.get(y4) } };
        } else {
            self.external.c.memory.set(self.external.c.ret_llx, llx);
            self.external.c.memory.set(self.external.c.ret_lly, lly);
            self.external.c.ret_urx = urx;
            self.external.c.ret_ury = ury;
        }
        self.external.c.memory.leave(frame);
    }

    fn matrixtransformpoint(&mut self, x: i32, y: i32) {
        if self.external.c.page_mode != 0 && self.external.c.matrix_stack_used > 0 {
            self.do_matrixtransform(x, y, self.external.c.ret_llx, self.external.c.ret_lly);
        } else {
            self.external.c.memory.set(self.external.c.ret_llx, x);
            self.external.c.memory.set(self.external.c.ret_lly, y);
        }
    }

    pub(crate) fn c_matrixrecalculate(&mut self, urx: i32) {
        self.c_matrixtransformrect(self.external.c.last_llx, self.external.c.last_lly, urx, self.external.c.last_ury);
    }
}
