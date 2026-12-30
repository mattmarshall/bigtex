//! From `writet1`.

use crate::Tex;
use crate::strings::StrNumber;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn enc_getline(&mut self) {
        let mut p: Ptr<i8> = Ptr::null();
        let mut c: i32 = 0;
        'restart: loop {
            if self.external.c.memory.feof(self.external.c.memory.get(self.external.c.enc_file)) != 0 {
                self.pdftex_fail(c!(b"unexpected end of file"), &[]);
            }
            p = self.external.c.enc_line;
            loop {
                c = self.external.c.memory.getc(self.external.c.memory.get(self.external.c.enc_file));
                if c == 9 {
                    c = 32;
                }
                if c == 13 || c == -1 {
                    c = 10;
                }
                if c != b' ' as i32 || p > self.external.c.enc_line && self.external.c.memory.get(p.at(-1)) as i32 != 32 {
                    if (p.since(self.external.c.enc_line) + 1) as u32 > 4096 {
                        self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/writet1.c").into(), (223_i32).into()]);
                    }
                    let old = p;
                    p = old.at(1);
                    self.external.c.memory.set(old, c as i8);
                }
                if c == 10 {
                    break;
                }
            }
            if (p.since(self.external.c.enc_line) + 2) as u32 > 4096 {
                self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/writet1.c").into(), (225_i32).into()]);
            }
            if p.since(self.external.c.enc_line) > 1 && self.external.c.memory.get(p.at(-1)) as i32 != 10 {
                let old_2 = p;
                p = old_2.at(1);
                self.external.c.memory.set(old_2, 10);
            }
            if p.since(self.external.c.enc_line) > 2 && self.external.c.memory.get(p.at(-2)) as i32 == 32 {
                self.external.c.memory.set(p.at(-2), 10);
                p = p.at(-1);
            }
            self.external.c.memory.set(p, 0);
            if p.since(self.external.c.enc_line) < 2 || self.external.c.memory.get(self.external.c.enc_line) as i32 == b'%' as i32 {
                continue 'restart;
            }
            break 'restart;
        }
    }

    pub(crate) fn load_enc_file(&mut self, enc_name: Ptr<i8>) -> Ptr<Ptr<i8>> {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(4096);
        let mut p: Ptr<i8> = Ptr::null();
        let mut r: Ptr<i8> = Ptr::null();
        let mut i: i32 = 0;
        let mut names_count: i32 = 0;
        let mut glyph_names: Ptr<Ptr<i8>> = Ptr::null();
        self.external.c.cur_file_name = enc_name;
        let value = self.maketexstring(self.external.c.cur_file_name);
        let value_2 = self.getnullstr();
        let value_3 = self.getnullstr();
        self.files.pack_file_name(StrNumber(value), StrNumber(value_2), StrNumber(value_3), &mut self.strings);
        if self.open_input(self.external.c.enc_file, 44, c!(b"rb")) == 0 {
            self.pdftex_fail(c!(b"cannot open encoding file for reading"), &[]);
        }
        glyph_names = self.external.c.memory.xmalloc(2048).cast::<Ptr<i8>>();
        i = 0;
        while i < 256 {
            self.external.c.memory.set(glyph_names.at(i), self.external.c.notdef);
            i += 1;
        }
        self.tex_printf(c!(b"%s"), &[c!(b"{").into()]);
        let copy = self.name_of_file_copy();
        self.external.c.cur_file_name = copy.at(1 - 1).cast();
        self.tex_printf(c!(b"%s"), &[self.external.c.cur_file_name.into()]);
        self.enc_getline();
        if self.external.c.memory.get(self.external.c.enc_line) as i32 != b'/' as i32 || {
            r = self.external.c.memory.index(self.external.c.enc_line, b'[' as i32);
            r.is_null()
        } {
            {
                let value_4 = self.external.c.memory.index(self.external.c.enc_line, 0);
                r = value_4.at(-1);
                if self.external.c.memory.get(r) as i32 == 10 {
                    self.external.c.memory.set(r, 0);
                }
            }
            self.pdftex_fail(c!(b"invalid encoding vector (a name or `[' missing): `%s'"), &[self.external.c.enc_line.into()]);
        }
        names_count = 0;
        r = r.at(1);
        if self.external.c.memory.get(r) as i32 == b' ' as i32 {
            r = r.at(1);
        }
        'done: {
            loop {
                while self.external.c.memory.get(r) as i32 == b'/' as i32 {
                    p = buf;
                    r = r.at(1);
                    while self.external.c.memory.get(r) as i32 != b' ' as i32 && self.external.c.memory.get(r) as i32 != 10 && self.external.c.memory.get(r) as i32 != b']' as i32 && self.external.c.memory.get(r) as i32 != b'/' as i32 {
                        let old = r;
                        r = old.at(1);
                        let old_2 = p;
                        p = old_2.at(1);
                        self.external.c.memory.set(old_2, self.external.c.memory.get(old));
                    }
                    self.external.c.memory.set(p, 0);
                    if self.external.c.memory.get(r) as i32 == b' ' as i32 {
                        r = r.at(1);
                    }
                    if names_count > 255 {
                        self.pdftex_fail(c!(b"encoding vector contains more than 256 names"), &[]);
                    }
                    if self.external.c.memory.strcmp(buf, self.external.c.notdef) != 0 {
                        let value_5 = self.external.c.memory.xstrdup(buf);
                        self.external.c.memory.set(glyph_names.at(names_count), value_5);
                    }
                    names_count += 1;
                }
                if self.external.c.memory.get(r) as i32 != 10 && self.external.c.memory.get(r) as i32 != b'%' as i32 {
                    let value_6 = self.external.c.memory.strlen(c!(b"] def"));
                    if self.external.c.memory.strncmp(r, c!(b"] def"), value_6) == 0 {
                        break 'done;
                    } else {
                        {
                            let value_7 = self.external.c.memory.index(self.external.c.enc_line, 0);
                            r = value_7.at(-1);
                            if self.external.c.memory.get(r) as i32 == 10 {
                                self.external.c.memory.set(r, 0);
                            }
                        }
                        self.pdftex_fail(c!(b"invalid encoding vector: a name or `] def' expected: `%s'"), &[self.external.c.enc_line.into()]);
                    }
                }
                self.enc_getline();
                r = self.external.c.enc_line;
            }
        }
        self.external.c.memory.xfclose(self.external.c.memory.get(self.external.c.enc_file), self.external.c.cur_file_name);
        self.tex_printf(c!(b"%s"), &[c!(b"}").into()]);
        self.external.c.cur_file_name = Ptr::null();
        let result = glyph_names;
        self.external.c.memory.leave(frame);
        result
    }

    fn t1_check_pfa(&mut self) {
        let c: i32 = self.external.c.memory.getc(self.external.c.t1_file);
        self.external.c.t1_pfa = if c != 128 { 1 } else { 0 };
        self.external.c.memory.ungetc(c, self.external.c.t1_file);
    }

    fn t1_getbyte(&mut self) -> i32 {
        let mut c: i32 = self.external.c.memory.getc(self.external.c.t1_file);
        if self.external.c.t1_pfa != 0 {
            return c;
        }
        if self.external.c.t1_block_length == 0 {
            if c != 128 {
                self.pdftex_fail(c!(b"invalid marker"), &[]);
            }
            c = self.external.c.memory.getc(self.external.c.t1_file);
            if c == 3 {
                while self.external.c.memory.feof(self.external.c.t1_file) == 0 {
                    self.external.c.memory.getc(self.external.c.t1_file);
                }
                return -1;
            }
            self.external.c.t1_block_length = (self.external.c.memory.getc(self.external.c.t1_file) & 255) as i64;
            let value = ((self.external.c.memory.getc(self.external.c.t1_file) & 255) << 8) as i64;
            self.external.c.t1_block_length |= value;
            let value_2 = ((self.external.c.memory.getc(self.external.c.t1_file) & 255) << 16) as i64;
            self.external.c.t1_block_length |= value_2;
            let value_3 = ((self.external.c.memory.getc(self.external.c.t1_file) & 255) << 24) as i64;
            self.external.c.t1_block_length |= value_3;
            c = self.external.c.memory.getc(self.external.c.t1_file);
        }
        self.external.c.t1_block_length -= 1;
        c
    }

    fn hexval(&mut self, c: i32) -> i32 {
        if c >= b'A' as i32 && c <= b'F' as i32 {
            return c - b'A' as i32 + 10;
        } else if c >= b'a' as i32 && c <= b'f' as i32 {
            return c - b'a' as i32 + 10;
        } else if c >= b'0' as i32 && c <= b'9' as i32 {
            return c - b'0' as i32;
        } else {
            return -1;
        }
    }

    fn edecrypt(&mut self, mut cipher: u8) -> u8 {
        let mut plain: u8 = 0;
        if self.external.c.t1_pfa != 0 {
            while cipher as i32 == 10 || cipher as i32 == 13 {
                cipher = self.t1_getbyte() as u8;
            }
            let value = self.t1_getbyte();
            cipher = ((self.hexval(cipher as i32) << 4) + self.hexval(value)) as u8;
            self.external.c.last_hexbyte = cipher as i32;
        }
        plain = (cipher as i32 ^ self.external.c.t1_dr as i32 >> 8) as u8;
        self.external.c.t1_dr = (cipher as i32).wrapping_add(self.external.c.t1_dr as i32).wrapping_mul(self.external.c.t1_c1 as i32).wrapping_add(self.external.c.t1_c2 as i32) as u16;
        plain
    }

    fn cdecrypt(&mut self, cipher: u8, cr: Ptr<u16>) -> u8 {
        let plain: u8 = (cipher as i32 ^ self.external.c.memory.get(cr) as i32 >> 8) as u8;
        self.external.c.memory.set(cr, (cipher as i32).wrapping_add(self.external.c.memory.get(cr) as i32).wrapping_mul(self.external.c.t1_c1 as i32).wrapping_add(self.external.c.t1_c2 as i32) as u16);
        plain
    }

    fn eencrypt(&mut self, plain: u8) -> u8 {
        let cipher: u8 = (plain as i32 ^ self.external.c.t1_er as i32 >> 8) as u8;
        self.external.c.t1_er = (cipher as i32).wrapping_add(self.external.c.t1_er as i32).wrapping_mul(self.external.c.t1_c1 as i32).wrapping_add(self.external.c.t1_c2 as i32) as u16;
        cipher
    }

    fn cencrypt(&mut self, plain: u8, cr: Ptr<u16>) -> u8 {
        let cipher: u8 = (plain as i32 ^ self.external.c.memory.get(cr) as i32 >> 8) as u8;
        self.external.c.memory.set(cr, (cipher as i32).wrapping_add(self.external.c.memory.get(cr) as i32).wrapping_mul(self.external.c.t1_c1 as i32).wrapping_add(self.external.c.t1_c2 as i32) as u16);
        cipher
    }

    pub(crate) fn eol(&mut self, s: Ptr<i8>) -> Ptr<i8> {
        let mut p: Ptr<i8> = self.external.c.memory.index(s, 0);
        if p.since(s) > 1 && self.external.c.memory.get(p.at(-1)) as i32 != 10 {
            let old = p;
            p = old.at(1);
            self.external.c.memory.set(old, 10);
            self.external.c.memory.set(p, 0);
        }
        p
    }

    fn t1_scan_num(&mut self, mut p: Ptr<i8>, r: Ptr<Ptr<i8>>) -> f32 {
        let frame = self.external.c.memory.enter();
        let f = self.external.c.memory.local::<f32>(1);
        if self.external.c.memory.get(p) as i32 == b' ' as i32 {
            p = p.at(1);
        }
        if self.external.c.memory.sscanf(p, c!(b"%g"), &[f.into()]) != 1 {
            {
                let value = self.external.c.memory.index(self.external.c.t1_line_array, 0);
                p = value.at(-1);
                if self.external.c.memory.get(p) as i32 == 10 {
                    self.external.c.memory.set(p, 0);
                }
            }
            self.pdftex_fail(c!(b"a number expected: `%s'"), &[self.external.c.t1_line_array.into()]);
        }
        if !r.is_null() {
            while self.external.c.memory.isdigit(self.external.c.memory.get(p) as u8 as i32) != 0 || self.external.c.memory.get(p) as i32 == b'.' as i32 || self.external.c.memory.get(p) as i32 == b'e' as i32 || self.external.c.memory.get(p) as i32 == b'E' as i32 || self.external.c.memory.get(p) as i32 == b'+' as i32 || self.external.c.memory.get(p) as i32 == b'-' as i32 {
                p = p.at(1);
            }
            self.external.c.memory.set(r, p);
        }
        let result = self.external.c.memory.get(f);
        self.external.c.memory.leave(frame);
        result
    }

    fn str_suffix(&mut self, begin_buf: Ptr<i8>, end_buf: Ptr<i8>, s: Ptr<i8>) -> i32 {
        let mut s1: Ptr<i8> = end_buf.at(-1);
        let value = self.external.c.memory.index(s, 0);
        let mut s2: Ptr<i8> = value.at(-1);
        if self.external.c.memory.get(s1) as i32 == 10 {
            s1 = s1.at(-1);
        }
        while s1 >= begin_buf && s2 >= s {
            let old = s1;
            s1 = old.at(-1);
            let old_2 = s2;
            s2 = old_2.at(-1);
            if self.external.c.memory.get(old) as i32 != self.external.c.memory.get(old_2) as i32 {
                return 0;
            }
        }
        i32::from(s2 < s)
    }

    fn t1_getline(&mut self) {
        let mut c: i32 = 0;
        let mut l: i32 = 0;
        let mut eexec_scan: i32 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        'restart: loop {
            if self.external.c.memory.feof(self.external.c.t1_file) != 0 {
                self.pdftex_fail(c!(b"unexpected end of file"), &[]);
            }
            self.external.c.t1_line_ptr = self.external.c.t1_line_array;
            if self.external.c.t1_line_array.is_null() {
                self.external.c.t1_line_limit = 16;
                if 1 > self.external.c.t1_line_limit as u32 {
                    self.external.c.t1_line_limit = 1;
                }
                self.external.c.t1_line_array = self.external.c.memory.xmalloc(self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                self.external.c.t1_line_ptr = self.external.c.t1_line_array;
            } else if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 1) as u32 > self.external.c.t1_line_limit as u32 {
                self.external.c.last_ptr_index = self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as u64;
                self.external.c.t1_line_limit = self.external.c.t1_line_limit.wrapping_mul(2);
                if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 1) as u32 > self.external.c.t1_line_limit as u32 {
                    self.external.c.t1_line_limit = (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 1) as u64;
                }
                if self.external.c.t1_line_limit as u32 > 2147483647 {
                    self.pdftex_fail(c!(b"t1_line_array exceeds size limit"), &[]);
                }
                self.external.c.t1_line_array = self.external.c.memory.xrealloc(self.external.c.t1_line_array.cast::<Void>(), self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                self.external.c.t1_line_ptr = self.external.c.t1_line_array.at(self.external.c.last_ptr_index);
            }
            self.external.c.t1_cslen = 0;
            eexec_scan = 0;
            c = self.t1_getbyte();
            'exit: {
                if c == -1 {
                    break 'exit;
                }
                while self.external.c.memory.feof(self.external.c.t1_file) == 0 {
                    if self.external.c.t1_in_eexec == 1 {
                        c = self.edecrypt(c as u8) as i32;
                    }
                    if self.external.c.t1_line_array.is_null() {
                        self.external.c.t1_line_limit = 16;
                        if 1 > self.external.c.t1_line_limit as u32 {
                            self.external.c.t1_line_limit = 1;
                        }
                        self.external.c.t1_line_array = self.external.c.memory.xmalloc(self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                        self.external.c.t1_line_ptr = self.external.c.t1_line_array;
                    } else if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 1) as u32 > self.external.c.t1_line_limit as u32 {
                        self.external.c.last_ptr_index = self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as u64;
                        self.external.c.t1_line_limit = self.external.c.t1_line_limit.wrapping_mul(2);
                        if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 1) as u32 > self.external.c.t1_line_limit as u32 {
                            self.external.c.t1_line_limit = (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 1) as u64;
                        }
                        if self.external.c.t1_line_limit as u32 > 2147483647 {
                            self.pdftex_fail(c!(b"t1_line_array exceeds size limit"), &[]);
                        }
                        self.external.c.t1_line_array = self.external.c.memory.xrealloc(self.external.c.t1_line_array.cast::<Void>(), self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                        self.external.c.t1_line_ptr = self.external.c.t1_line_array.at(self.external.c.last_ptr_index);
                    }
                    if c == 9 {
                        c = 32;
                    }
                    if c == 13 || c == -1 {
                        c = 10;
                    }
                    if c != b' ' as i32 || self.external.c.t1_line_ptr > self.external.c.t1_line_array && self.external.c.memory.get(self.external.c.t1_line_ptr.at(-1)) as i32 != 32 {
                        if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 1) as u32 > self.external.c.t1_line_limit as u32 {
                            self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/writet1.c").into(), (422_i32).into()]);
                        }
                        let old = self.external.c.t1_line_ptr;
                        self.external.c.t1_line_ptr = old.at(1);
                        self.external.c.memory.set(old, c as i8);
                    }
                    if self.external.c.t1_in_eexec == 0 && eexec_scan >= 0 && eexec_scan < self.external.c.t1_getline_eexec_len {
                        if self.external.c.memory.get(self.external.c.t1_line_array.at(eexec_scan)) as i32 == self.external.c.memory.get(self.external.c.t1_getline_eexec_str.at(eexec_scan)) as i32 {
                            eexec_scan += 1;
                        } else {
                            eexec_scan = -1;
                        }
                    }
                    if c == 10 || self.external.c.t1_pfa != 0 && eexec_scan == self.external.c.t1_getline_eexec_len && c == 32 {
                        break;
                    }
                    if self.external.c.t1_cs != 0 && self.external.c.t1_cslen as i32 == 0 && self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) > 4 && (self.str_suffix(self.external.c.t1_line_array, self.external.c.t1_line_ptr, c!(b" RD ")) != 0 || self.str_suffix(self.external.c.t1_line_array, self.external.c.t1_line_ptr, c!(b" -| ")) != 0) {
                        p = self.external.c.t1_line_ptr.at(-5);
                        while self.external.c.memory.get(p) as i32 != b' ' as i32 {
                            p = p.at(-1);
                        }
                        l = self.t1_scan_num(p.at(1), Ptr::null()) as i32;
                        self.external.c.t1_cslen = l as u16;
                        self.external.c.cs_start = self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as i32;
                        if self.external.c.t1_line_array.is_null() {
                            self.external.c.t1_line_limit = 16;
                            if l as u32 > self.external.c.t1_line_limit as u32 {
                                self.external.c.t1_line_limit = l as u64;
                            }
                            self.external.c.t1_line_array = self.external.c.memory.xmalloc(self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                            self.external.c.t1_line_ptr = self.external.c.t1_line_array;
                        } else if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + l as i64) as u32 > self.external.c.t1_line_limit as u32 {
                            self.external.c.last_ptr_index = self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as u64;
                            self.external.c.t1_line_limit = self.external.c.t1_line_limit.wrapping_mul(2);
                            if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + l as i64) as u32 > self.external.c.t1_line_limit as u32 {
                                self.external.c.t1_line_limit = (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + l as i64) as u64;
                            }
                            if self.external.c.t1_line_limit as u32 > 2147483647 {
                                self.pdftex_fail(c!(b"t1_line_array exceeds size limit"), &[]);
                            }
                            self.external.c.t1_line_array = self.external.c.memory.xrealloc(self.external.c.t1_line_array.cast::<Void>(), self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                            self.external.c.t1_line_ptr = self.external.c.t1_line_array.at(self.external.c.last_ptr_index);
                        }
                        while {
                            let old_2 = l;
                            l -= 1;
                            old_2 > 0
                        } {
                            let value = self.t1_getbyte() as u8;
                            let old_3 = self.external.c.t1_line_ptr;
                            self.external.c.t1_line_ptr = old_3.at(1);
                            let value_2 = self.edecrypt(value) as i8;
                            self.external.c.memory.set(old_3, value_2);
                        }
                    }
                    c = self.t1_getbyte();
                }
                if self.external.c.t1_line_array.is_null() {
                    self.external.c.t1_line_limit = 16;
                    if 2 > self.external.c.t1_line_limit as u32 {
                        self.external.c.t1_line_limit = 2;
                    }
                    self.external.c.t1_line_array = self.external.c.memory.xmalloc(self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                    self.external.c.t1_line_ptr = self.external.c.t1_line_array;
                } else if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 2) as u32 > self.external.c.t1_line_limit as u32 {
                    self.external.c.last_ptr_index = self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as u64;
                    self.external.c.t1_line_limit = self.external.c.t1_line_limit.wrapping_mul(2);
                    if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 2) as u32 > self.external.c.t1_line_limit as u32 {
                        self.external.c.t1_line_limit = (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 2) as u64;
                    }
                    if self.external.c.t1_line_limit as u32 > 2147483647 {
                        self.pdftex_fail(c!(b"t1_line_array exceeds size limit"), &[]);
                    }
                    self.external.c.t1_line_array = self.external.c.memory.xrealloc(self.external.c.t1_line_array.cast::<Void>(), self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                    self.external.c.t1_line_ptr = self.external.c.t1_line_array.at(self.external.c.last_ptr_index);
                }
                if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) + 2) as u32 > self.external.c.t1_line_limit as u32 {
                    self.pdftex_fail(c!(b"buffer overflow at file %s, line %d"), &[c!(b"external/_main~engine~engine_pdftex_c/texk/web2c/pdftexdir/writet1.c").into(), (445_i32).into()]);
                }
                if self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) > 1 && self.external.c.memory.get(self.external.c.t1_line_ptr.at(-1)) as i32 != 10 {
                    let old_4 = self.external.c.t1_line_ptr;
                    self.external.c.t1_line_ptr = old_4.at(1);
                    self.external.c.memory.set(old_4, 10);
                }
                if self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) > 2 && self.external.c.memory.get(self.external.c.t1_line_ptr.at(-2)) as i32 == 32 {
                    self.external.c.memory.set(self.external.c.t1_line_ptr.at(-2), 10);
                    self.external.c.t1_line_ptr = self.external.c.t1_line_ptr.at(-1);
                }
                self.external.c.memory.set(self.external.c.t1_line_ptr, 0);
                if self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) < 2 {
                    continue 'restart;
                }
                if eexec_scan == self.external.c.t1_getline_eexec_len {
                    self.external.c.t1_in_eexec = 1;
                }
            }
            break 'restart;
        }
        self.external.c.t1_buf_ptr = self.external.c.t1_buf_array;
        if self.external.c.t1_buf_array.is_null() {
            self.external.c.t1_buf_limit = self.external.c.t1_line_limit;
            if self.external.c.t1_line_limit as u32 > self.external.c.t1_buf_limit as u32 {
                self.external.c.t1_buf_limit = self.external.c.t1_line_limit;
            }
            self.external.c.t1_buf_array = self.external.c.memory.xmalloc(self.external.c.t1_buf_limit.wrapping_mul(1)).cast::<i8>();
            self.external.c.t1_buf_ptr = self.external.c.t1_buf_array;
        } else if (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64).wrapping_add(self.external.c.t1_line_limit) as u32 > self.external.c.t1_buf_limit as u32 {
            self.external.c.last_ptr_index = self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64;
            self.external.c.t1_buf_limit = self.external.c.t1_buf_limit.wrapping_mul(2);
            if (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64).wrapping_add(self.external.c.t1_line_limit) as u32 > self.external.c.t1_buf_limit as u32 {
                self.external.c.t1_buf_limit = (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64).wrapping_add(self.external.c.t1_line_limit);
            }
            if self.external.c.t1_buf_limit as u32 > 2147483647 {
                self.pdftex_fail(c!(b"t1_buf_array exceeds size limit"), &[]);
            }
            self.external.c.t1_buf_array = self.external.c.memory.xrealloc(self.external.c.t1_buf_array.cast::<Void>(), self.external.c.t1_buf_limit.wrapping_mul(1)).cast::<i8>();
            self.external.c.t1_buf_ptr = self.external.c.t1_buf_array.at(self.external.c.last_ptr_index);
        }
    }

    fn t1_putline(&mut self) {
        let mut p: Ptr<i8> = self.external.c.t1_line_array;
        if self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) <= 1 {
            return;
        }
        if self.external.c.t1_eexec_encrypt != 0 {
            while p < self.external.c.t1_line_ptr {
                let old = p;
                p = old.at(1);
                let value = self.eencrypt(self.external.c.memory.get(old) as u8);
                self.fb_putchar(value);
            }
        } else {
            while p < self.external.c.t1_line_ptr {
                let old_2 = p;
                p = old_2.at(1);
                self.fb_putchar(self.external.c.memory.get(old_2) as u8);
            }
        }
    }

    fn t1_puts(&mut self, s: Ptr<i8>) {
        if s != self.external.c.t1_line_array {
            self.external.c.memory.strcpy(self.external.c.t1_line_array, s);
        }
        self.external.c.t1_line_ptr = self.external.c.memory.index(self.external.c.t1_line_array, 0);
        self.t1_putline();
    }

    fn t1_printf(&mut self, fmt: Ptr<i8>, arguments: &[Argument]) {
        self.external.c.memory.vsprintf(self.external.c.t1_line_array, fmt, arguments);
        self.t1_puts(self.external.c.t1_line_array);
    }

    fn t1_init_params(&mut self, open_name_prefix: Ptr<i8>) {
        self.tex_printf(c!(b"%s"), &[open_name_prefix.into()]);
        self.tex_printf(c!(b"%s"), &[self.external.c.cur_file_name.into()]);
        self.external.c.t1_lenIV = 4;
        self.external.c.t1_dr = 55665;
        self.external.c.t1_er = 55665;
        self.external.c.t1_in_eexec = 0;
        self.external.c.t1_cs = 0;
        self.external.c.t1_scan = 1;
        self.external.c.t1_synthetic = 0;
        self.external.c.t1_eexec_encrypt = 0;
        self.external.c.t1_block_length = 0;
        self.t1_check_pfa();
    }

    fn t1_close_font_file(&mut self, close_name_suffix: Ptr<i8>) {
        self.tex_printf(c!(b"%s"), &[close_name_suffix.into()]);
        self.external.c.memory.xfclose(self.external.c.t1_file, self.external.c.cur_file_name);
        self.external.c.cur_file_name = Ptr::null();
    }

    fn t1_check_block_len(&mut self, decrypt: i32) {
        let mut l: i32 = 0;
        let mut c: i32 = 0;
        if self.external.c.t1_block_length == 0 {
            return;
        }
        c = self.t1_getbyte();
        if decrypt != 0 {
            c = self.edecrypt(c as u8) as i32;
        }
        l = self.external.c.t1_block_length as i32;
        if !(l == 0 && (c == 10 || c == 13)) {
            self.pdftex_fail(c!(b"%i bytes more than expected"), &[(l + 1).into()]);
        }
    }

    fn t1_start_eexec(&mut self) {
        let mut i: i32 = 0;
        assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).type_()) as i32 & 1 != 0);
        self.external.c.t1_length1 = self.fb_offset() - self.external.c.t1_save_offset;
        self.external.c.t1_save_offset = self.fb_offset();
        if self.external.c.t1_pfa == 0 {
            self.t1_check_block_len(0);
        }
        self.external.c.t1_line_ptr = self.external.c.t1_line_array;
        i = 0;
        while i < 4 {
            let value = self.t1_getbyte() as u8;
            self.edecrypt(value);
            let old = self.external.c.t1_line_ptr;
            self.external.c.t1_line_ptr = old.at(1);
            self.external.c.memory.set(old, 0);
            i += 1;
        }
        self.external.c.t1_eexec_encrypt = 1;
        self.t1_putline();
    }

    fn t1_stop_eexec(&mut self) {
        let mut c: i32 = 0;
        assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).type_()) as i32 & 1 != 0);
        self.external.c.t1_length2 = self.fb_offset() - self.external.c.t1_save_offset;
        self.external.c.t1_save_offset = self.fb_offset();
        self.external.c.t1_eexec_encrypt = 0;
        if self.external.c.t1_pfa == 0 {
            self.t1_check_block_len(1);
        } else {
            let value = self.t1_getbyte() as u8;
            c = self.edecrypt(value) as i32;
            if !(c == 10 || c == 13) {
                if self.external.c.last_hexbyte == 0 {
                    self.t1_puts(c!(b"00"));
                } else {
                    self.pdftex_fail(c!(b"unexpected data after eexec"), &[]);
                }
            }
        }
        self.external.c.t1_cs = 0;
        self.external.c.t1_in_eexec = 2;
    }

    fn t1_modify_fm(&mut self) {
        let frame = self.external.c.memory.enter();
        let a = self.external.c.memory.local::<f32>(6);
        let q = self.external.c.memory.local::<Ptr<i8>>(1);
        let mut i: i32 = 0;
        let mut c: i32 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        let mut r: Ptr<i8> = Ptr::null();
        p = self.external.c.memory.index(self.external.c.t1_line_array, b'[' as i32);
        if p.is_null() {
            p = self.external.c.memory.index(self.external.c.t1_line_array, b'{' as i32);
            if p.is_null() {
                {
                    let value = self.external.c.memory.index(self.external.c.t1_line_array, 0);
                    p = value.at(-1);
                    if self.external.c.memory.get(p) as i32 == 10 {
                        self.external.c.memory.set(p, 0);
                    }
                }
                self.pdftex_fail(c!(b"FontMatrix: an array expected: `%s'"), &[self.external.c.t1_line_array.into()]);
            }
        }
        let old = p;
        p = old.at(1);
        c = self.external.c.memory.get(old) as i32;
        self.external.c.memory.strncpy(self.external.c.t1_buf_array, self.external.c.t1_line_array, p.since(self.external.c.t1_line_array) as u64);
        r = self.external.c.t1_buf_array.at(p.since(self.external.c.t1_line_array));
        i = 0;
        while i < 6 {
            let value_2 = self.t1_scan_num(p, q);
            self.external.c.memory.set(a.at(i), value_2);
            p = self.external.c.memory.get(q);
            i += 1;
        }
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()) != 0 {
            self.external.c.memory.set(a, (self.external.c.memory.get(a) as f64 + self.external.c.memory.get(a.at(1)) as f64 * (self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()) as f64 * 0.001)) as f32);
            let place = a.at(2);
            self.external.c.memory.set(place, (self.external.c.memory.get(place) as f64 + self.external.c.memory.get(a.at(3)) as f64 * (self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()) as f64 * 0.001)) as f32);
            let place_2 = a.at(4);
            self.external.c.memory.set(place_2, (self.external.c.memory.get(place_2) as f64 + self.external.c.memory.get(a.at(5)) as f64 * (self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()) as f64 * 0.001)) as f32);
        }
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).extend()) != 0 {
            {
                self.external.c.memory.set(a, (self.external.c.memory.get(a) as f64 * (self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).extend()) as f64 * 0.001)) as f32);
                let place_3 = a.at(2);
                self.external.c.memory.set(place_3, (self.external.c.memory.get(place_3) as f64 * (self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).extend()) as f64 * 0.001)) as f32);
                let place_4 = a.at(4);
                self.external.c.memory.set(place_4, (self.external.c.memory.get(place_4) as f64 * (self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).extend()) as f64 * 0.001)) as f32);
            }
        }
        i = 0;
        while i < 6 {
            self.external.c.memory.sprintf(r, c!(b"%g "), &[(self.external.c.memory.get(a.at(i)) as f64).into()]);
            r = self.external.c.memory.index(r, 0);
            i += 1;
        }
        if c == b'[' as i32 {
            while self.external.c.memory.get(p) as i32 != b']' as i32 && self.external.c.memory.get(p) as i32 != 0 {
                p = p.at(1);
            }
        } else {
            while self.external.c.memory.get(p) as i32 != b'}' as i32 && self.external.c.memory.get(p) as i32 != 0 {
                p = p.at(1);
            }
        }
        if self.external.c.memory.get(p) as i32 == 0 {
            {
                let value_3 = self.external.c.memory.index(self.external.c.t1_line_array, 0);
                p = value_3.at(-1);
                if self.external.c.memory.get(p) as i32 == 10 {
                    self.external.c.memory.set(p, 0);
                }
            }
            self.pdftex_fail(c!(b"FontMatrix: cannot find the corresponding character to '%c': `%s'"), &[c.into(), self.external.c.t1_line_array.into()]);
        }
        self.external.c.memory.strcpy(r, p);
        self.external.c.memory.strcpy(self.external.c.t1_line_array, self.external.c.t1_buf_array);
        self.external.c.t1_line_ptr = self.eol(self.external.c.t1_line_array);
        self.external.c.memory.leave(frame);
    }

    fn t1_modify_italic(&mut self) {
        let frame = self.external.c.memory.enter();
        let r = self.external.c.memory.local::<Ptr<i8>>(1);
        let mut a: f32 = 0.0;
        let mut p: Ptr<i8> = Ptr::null();
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        p = self.external.c.memory.index(self.external.c.t1_line_array, b' ' as i32);
        self.external.c.memory.strncpy(self.external.c.t1_buf_array, self.external.c.t1_line_array, (p.since(self.external.c.t1_line_array) + 1) as u64);
        a = self.t1_scan_num(p.at(1), r);
        a = (a as f64 - (self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()) as f64 * 0.001).atan() * (180.0 / 3.1415926535897931)) as f32;
        self.external.c.memory.sprintf(self.external.c.t1_buf_array.at(p.since(self.external.c.t1_line_array) + 1), c!(b"%g"), &[(a as f64).into()]);
        let value = self.external.c.memory.index(self.external.c.t1_buf_array, 0);
        self.external.c.memory.strcpy(value, self.external.c.memory.get(r));
        self.external.c.memory.strcpy(self.external.c.t1_line_array, self.external.c.t1_buf_array);
        self.external.c.t1_line_ptr = self.eol(self.external.c.t1_line_array);
        let value_2 = self.round(a as f64);
        self.external.c.memory.set(self.external.c.fd_cur.font_dim().at(3).val(), value_2);
        self.external.c.memory.set(self.external.c.fd_cur.font_dim().at(3).set(), 1);
        self.external.c.memory.leave(frame);
    }

    fn t1_scan_keys(&mut self) {
        let frame = self.external.c.memory.enter();
        let r = self.external.c.memory.local::<Ptr<i8>>(1);
        let mut i: i32 = 0;
        let mut k: i32 = 0;
        let mut p: Ptr<i8> = Ptr::null();
        let mut q: Ptr<i8> = Ptr::null();
        let mut key: Ptr<KeyEntry> = Ptr::null();
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).extend()) != 0 || self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()) != 0 {
            let value = self.external.c.memory.strlen(c!(b"/FontMatrix"));
            if self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/FontMatrix"), value) == 0 {
                self.t1_modify_fm();
                self.external.c.memory.leave(frame);
                return;
            }
            let value_2 = self.external.c.memory.strlen(c!(b"/ItalicAngle"));
            if self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/ItalicAngle"), value_2) == 0 {
                self.t1_modify_italic();
                self.external.c.memory.leave(frame);
                return;
            }
        }
        let value_3 = self.external.c.memory.strlen(c!(b"/FontType"));
        if self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/FontType"), value_3) == 0 {
            let value_4 = self.external.c.memory.strlen(c!(b"FontType"));
            p = self.external.c.t1_line_array.at(value_4).at(1);
            i = self.t1_scan_num(p, Ptr::null()) as i32;
            if i != 1 {
                self.pdftex_fail(c!(b"Type%d fonts unsupported by pdfTeX"), &[i.into()]);
            }
            self.external.c.memory.leave(frame);
            return;
        }
        key = self.external.c.writet1_font_key;
        'repeat: while key.since(self.external.c.writet1_font_key) < 11 {
            if self.external.c.memory.get(self.external.c.memory.get(key.t1name())) as i32 != b'\0' as i32 && {
                let value_5 = self.external.c.memory.strlen(self.external.c.memory.get(key.t1name()));
                self.external.c.memory.strncmp(self.external.c.t1_line_array.at(1), self.external.c.memory.get(key.t1name()), value_5) == 0
            } {
                break 'repeat;
            }
            key = key.at(1);
        }
        if key.since(self.external.c.writet1_font_key) == 11 {
            self.external.c.memory.leave(frame);
            return;
        }
        let value_6 = self.external.c.memory.strlen(self.external.c.memory.get(key.t1name()));
        p = self.external.c.t1_line_array.at(value_6).at(1);
        if self.external.c.memory.get(p) as i32 == b' ' as i32 {
            p = p.at(1);
        }
        k = key.since(self.external.c.writet1_font_key) as i32;
        if k == 10 {
            if self.external.c.memory.get(p) as i32 != b'/' as i32 {
                {
                    let value_7 = self.external.c.memory.index(self.external.c.t1_line_array, 0);
                    p = value_7.at(-1);
                    if self.external.c.memory.get(p) as i32 == 10 {
                        self.external.c.memory.set(p, 0);
                    }
                }
                self.pdftex_fail(c!(b"a name expected: `%s'"), &[self.external.c.t1_line_array.into()]);
            }
            p = p.at(1);
            self.external.c.memory.set(r, p);
            q = self.external.c.t1_buf_array;
            while self.external.c.memory.get(p) as i32 != b' ' as i32 && self.external.c.memory.get(p) as i32 != 10 {
                let old = p;
                p = old.at(1);
                let old_2 = q;
                q = old_2.at(1);
                self.external.c.memory.set(old_2, self.external.c.memory.get(old));
            }
            self.external.c.memory.set(q, 0);
            if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()) != 0 {
                self.external.c.memory.sprintf(q, c!(b"-Slant_%i"), &[self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).slant()).into()]);
                q = self.external.c.memory.index(q, 0);
            }
            if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).extend()) != 0 {
                self.external.c.memory.sprintf(q, c!(b"-Extend_%i"), &[self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).extend()).into()]);
            }
            if !self.external.c.memory.get(self.external.c.fd_cur.fontname()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(self.external.c.fd_cur.fontname()).cast::<Void>());
            }
            self.external.c.memory.set(self.external.c.fd_cur.fontname(), Ptr::null());
            let value_8 = self.external.c.memory.xstrdup(self.external.c.t1_buf_array);
            self.external.c.memory.set(self.external.c.fd_cur.fontname(), value_8);
            if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).type_()) as i32 & 2 != 0 {
                assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).type_()) as i32 & 1 != 0);
                self.external.c.t1_fontname_offset = (self.fb_offset() as i64 + self.external.c.memory.get(r).since(self.external.c.t1_line_array)) as i32;
                self.external.c.memory.strcpy(self.external.c.t1_buf_array, p);
                self.external.c.memory.sprintf(self.external.c.memory.get(r), c!(b"ABCDEF+%s%s"), &[self.external.c.memory.get(self.external.c.fd_cur.fontname()).into(), self.external.c.t1_buf_array.into()]);
                self.external.c.t1_line_ptr = self.eol(self.external.c.memory.get(r));
            }
            self.external.c.memory.leave(frame);
            return;
        }
        if (k == 4 || k == 6) && (self.external.c.memory.get(p) as i32 == b'[' as i32 || self.external.c.memory.get(p) as i32 == b'{' as i32) {
            p = p.at(1);
        }
        if k == 6 {
            i = 0;
            while i < 4 {
                let value_9 = self.t1_scan_num(p, r) as i32;
                self.external.c.memory.set(self.external.c.fd_cur.font_dim().at(k).val(), value_9);
                self.external.c.memory.set(self.external.c.fd_cur.font_dim().at(k).set(), 1);
                p = self.external.c.memory.get(r);
                i += 1;
                k += 1;
            }
            self.external.c.memory.leave(frame);
            return;
        }
        let value_10 = self.t1_scan_num(p, Ptr::null()) as i32;
        self.external.c.memory.set(self.external.c.fd_cur.font_dim().at(k).val(), value_10);
        self.external.c.memory.set(self.external.c.fd_cur.font_dim().at(k).set(), 1);
        self.external.c.memory.leave(frame);
    }

    fn t1_scan_param(&mut self) {
        if self.external.c.t1_scan == 0 || self.external.c.memory.get(self.external.c.t1_line_array) as i32 != b'/' as i32 {
            return;
        }
        let value = self.external.c.memory.strlen(self.external.c.t1_scan_param_lenIV);
        if self.external.c.memory.strncmp(self.external.c.t1_line_array, self.external.c.t1_scan_param_lenIV, value) == 0 {
            let value_2 = self.external.c.memory.strlen(self.external.c.t1_scan_param_lenIV);
            self.external.c.t1_lenIV = self.t1_scan_num(self.external.c.t1_line_array.at(value_2), Ptr::null()) as i16;
            if (self.external.c.t1_lenIV as i32) < 0 {
                self.pdftex_fail(c!(b"negative value of lenIV is not supported"), &[]);
            }
            return;
        }
        self.t1_scan_keys();
    }

    fn copy_glyph_names(&mut self, glyph_names: Ptr<Ptr<i8>>, a: i32, b: i32) {
        if self.external.c.memory.get(glyph_names.at(b)) != self.external.c.notdef {
            if !self.external.c.memory.get(glyph_names.at(b)).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(glyph_names.at(b)).cast::<Void>());
            }
            self.external.c.memory.set(glyph_names.at(b), Ptr::null());
            self.external.c.memory.set(glyph_names.at(b), self.external.c.notdef);
        }
        if self.external.c.memory.get(glyph_names.at(a)) != self.external.c.notdef {
            let value = self.external.c.memory.xstrdup(self.external.c.memory.get(glyph_names.at(a)));
            self.external.c.memory.set(glyph_names.at(b), value);
        }
    }

    fn t1_builtin_enc(&mut self) -> Ptr<Ptr<i8>> {
        let frame = self.external.c.memory.enter();
        let i = self.external.c.memory.local::<i32>(1);
        let a = self.external.c.memory.local::<i32>(1);
        let b = self.external.c.memory.local::<i32>(1);
        let c = self.external.c.memory.local::<i32>(1);
        let mut counter: i32 = 0;
        let mut r: Ptr<i8> = Ptr::null();
        let mut p: Ptr<i8> = Ptr::null();
        let mut glyph_names: Ptr<Ptr<i8>> = Ptr::null();
        glyph_names = self.external.c.memory.xmalloc(2048).cast::<Ptr<i8>>();
        self.external.c.memory.set(i, 0);
        while self.external.c.memory.get(i) < 256 {
            self.external.c.memory.set(glyph_names.at(self.external.c.memory.get(i)), self.external.c.notdef);
            self.external.c.memory.set(i, self.external.c.memory.get(i) + 1);
        }
        if self.str_suffix(self.external.c.t1_line_array, self.external.c.t1_line_ptr, c!(b"def")) != 0 {
            let value = self.external.c.memory.strlen(c!(b"/Encoding"));
            if self.external.c.memory.sscanf(self.external.c.t1_line_array.at(value), c!(b"%255s"), &[self.external.c.t1_buf_array.into()]) == 1 && self.external.c.memory.strcmp(self.external.c.t1_buf_array, c!(b"StandardEncoding")) == 0 {
                self.external.c.t1_encoding = 0;
                self.external.c.memory.set(i, 0);
                while self.external.c.memory.get(i) < 256 {
                    if self.external.c.memory.get(self.external.c.standard_glyph_names.at(self.external.c.memory.get(i))) != self.external.c.notdef {
                        let value_2 = self.external.c.memory.xstrdup(self.external.c.memory.get(self.external.c.standard_glyph_names.at(self.external.c.memory.get(i))));
                        self.external.c.memory.set(glyph_names.at(self.external.c.memory.get(i)), value_2);
                    }
                    self.external.c.memory.set(i, self.external.c.memory.get(i) + 1);
                }
                let result = glyph_names;
                self.external.c.memory.leave(frame);
                return result;
            }
            self.pdftex_fail(c!(b"cannot subset font (unknown predefined encoding `%s')"), &[self.external.c.t1_buf_array.into()]);
        }
        self.external.c.t1_encoding = 1;
        let value_3 = self.external.c.memory.strlen(c!(b"/Encoding ["));
        if self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/Encoding ["), value_3) == 0 || {
            let value_4 = self.external.c.memory.strlen(c!(b"/Encoding["));
            self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/Encoding["), value_4) == 0
        } {
            let value_5 = self.external.c.memory.index(self.external.c.t1_line_array, b'[' as i32);
            r = value_5.at(1);
            if self.external.c.memory.get(r) as i32 == b' ' as i32 {
                r = r.at(1);
            }
            loop {
                while self.external.c.memory.get(r) as i32 == b'/' as i32 {
                    p = self.external.c.t1_buf_array;
                    r = r.at(1);
                    while self.external.c.memory.get(r) as i32 != 32 && self.external.c.memory.get(r) as i32 != 10 && self.external.c.memory.get(r) as i32 != b']' as i32 && self.external.c.memory.get(r) as i32 != b'/' as i32 {
                        let old = r;
                        r = old.at(1);
                        let old_2 = p;
                        p = old_2.at(1);
                        self.external.c.memory.set(old_2, self.external.c.memory.get(old));
                    }
                    self.external.c.memory.set(p, 0);
                    if self.external.c.memory.get(r) as i32 == b' ' as i32 {
                        r = r.at(1);
                    }
                    if counter > 255 {
                        self.pdftex_fail(c!(b"encoding vector contains more than 256 names"), &[]);
                    }
                    if self.external.c.memory.strcmp(self.external.c.t1_buf_array, self.external.c.notdef) != 0 {
                        let value_6 = self.external.c.memory.xstrdup(self.external.c.t1_buf_array);
                        self.external.c.memory.set(glyph_names.at(counter), value_6);
                    }
                    counter += 1;
                }
                if self.external.c.memory.get(r) as i32 != 10 && self.external.c.memory.get(r) as i32 != b'%' as i32 {
                    let value_7 = self.external.c.memory.strlen(c!(b"] def"));
                    if self.external.c.memory.strncmp(r, c!(b"] def"), value_7) == 0 || {
                        let value_8 = self.external.c.memory.strlen(c!(b"] readonly def"));
                        self.external.c.memory.strncmp(r, c!(b"] readonly def"), value_8) == 0
                    } {
                        break;
                    } else {
                        {
                            let value_9 = self.external.c.memory.index(self.external.c.t1_line_array, 0);
                            r = value_9.at(-1);
                            if self.external.c.memory.get(r) as i32 == 10 {
                                self.external.c.memory.set(r, 0);
                            }
                        }
                        self.pdftex_fail(c!(b"a name or `] def' or `] readonly def' expected: `%s'"), &[self.external.c.t1_line_array.into()]);
                    }
                }
                self.t1_getline();
                r = self.external.c.t1_line_array;
            }
        } else {
            p = self.external.c.memory.index(self.external.c.t1_line_array, 10);
            loop {
                if self.external.c.memory.get(p) as i32 == 10 {
                    self.t1_getline();
                    p = self.external.c.t1_line_array;
                }
                if self.external.c.memory.sscanf(p, c!(b"dup %i%255s put"), &[i.into(), self.external.c.t1_buf_array.into()]) == 2 && self.external.c.memory.get(self.external.c.t1_buf_array) as i32 == b'/' as i32 && (self.external.c.memory.get(i) >= 0 && self.external.c.memory.get(i) < 256) {
                    if self.external.c.memory.strcmp(self.external.c.t1_buf_array.at(1), self.external.c.notdef) != 0 {
                        let value_10 = self.external.c.memory.xstrdup(self.external.c.t1_buf_array.at(1));
                        self.external.c.memory.set(glyph_names.at(self.external.c.memory.get(i)), value_10);
                    }
                    let value_11 = self.external.c.memory.strstr(p, c!(b" put"));
                    let value_12 = self.external.c.memory.strlen(c!(b" put"));
                    p = value_11.at(value_12);
                    if self.external.c.memory.get(p) as i32 == b' ' as i32 {
                        p = p.at(1);
                    }
                } else if self.external.c.memory.sscanf(p, c!(b"dup dup %i exch %i get put"), &[b.into(), a.into()]) == 2 && (self.external.c.memory.get(a) >= 0 && self.external.c.memory.get(a) < 256) && (self.external.c.memory.get(b) >= 0 && self.external.c.memory.get(b) < 256) {
                    self.copy_glyph_names(glyph_names, self.external.c.memory.get(a), self.external.c.memory.get(b));
                    let value_13 = self.external.c.memory.strstr(p, c!(b" get put"));
                    let value_14 = self.external.c.memory.strlen(c!(b" get put"));
                    p = value_13.at(value_14);
                    if self.external.c.memory.get(p) as i32 == b' ' as i32 {
                        p = p.at(1);
                    }
                } else if self.external.c.memory.sscanf(p, c!(b"dup dup %i %i getinterval %i exch putinterval"), &[a.into(), c.into(), b.into()]) == 3 && (self.external.c.memory.get(a) >= 0 && self.external.c.memory.get(a) < 256) && (self.external.c.memory.get(b) >= 0 && self.external.c.memory.get(b) < 256) && (self.external.c.memory.get(c) >= 0 && self.external.c.memory.get(c) < 256) {
                    self.external.c.memory.set(i, 0);
                    while self.external.c.memory.get(i) < self.external.c.memory.get(c) {
                        self.copy_glyph_names(glyph_names, self.external.c.memory.get(a) + self.external.c.memory.get(i), self.external.c.memory.get(b) + self.external.c.memory.get(i));
                        self.external.c.memory.set(i, self.external.c.memory.get(i) + 1);
                    }
                    let value_15 = self.external.c.memory.strstr(p, c!(b" putinterval"));
                    let value_16 = self.external.c.memory.strlen(c!(b" putinterval"));
                    p = value_15.at(value_16);
                    if self.external.c.memory.get(p) as i32 == b' ' as i32 {
                        p = p.at(1);
                    }
                } else if (p == self.external.c.t1_line_array || p > self.external.c.t1_line_array && self.external.c.memory.get(p.at(-1)) as i32 == b' ' as i32) && self.external.c.memory.strcmp(p, c!(b"def\n")) == 0 {
                    let result_2 = glyph_names;
                    self.external.c.memory.leave(frame);
                    return result_2;
                } else {
                    while self.external.c.memory.get(p) as i32 != b' ' as i32 && self.external.c.memory.get(p) as i32 != 10 {
                        p = p.at(1);
                    }
                    if self.external.c.memory.get(p) as i32 == b' ' as i32 {
                        p = p.at(1);
                    }
                }
            }
        }
        let result_3 = glyph_names;
        self.external.c.memory.leave(frame);
        result_3
    }

    fn t1_check_end(&mut self) {
        if self.external.c.memory.feof(self.external.c.t1_file) != 0 {
            return;
        }
        self.t1_getline();
        let value = self.external.c.memory.strlen(c!(b"{restore}"));
        if self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"{restore}"), value) == 0 {
            self.t1_putline();
        }
    }

    fn t1_open_fontfile(&mut self, open_name_prefix: Ptr<i8>) -> i32 {
        let mut ff: Ptr<FfEntry> = Ptr::null();
        ff = self.check_ff_exist(self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).ff_name()), i32::from(self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).type_()) as i32 & 32 != 0));
        if !self.external.c.memory.get(ff.ff_path()).is_null() {
            self.external.c.cur_file_name = self.external.c.memory.get(ff.ff_path());
            self.external.c.t1_file = self.external.c.memory.xfopen(self.external.c.cur_file_name, c!(b"rb"));
            self.recorder_record_input(self.external.c.memory.get(ff.ff_path()));
        } else {
            self.external.c.cur_file_name = self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).ff_name());
            let value = self.maketexstring(self.external.c.cur_file_name);
            let value_2 = self.getnullstr();
            let value_3 = self.getnullstr();
            self.files.pack_file_name(StrNumber(value), StrNumber(value_2), StrNumber(value_3), &mut self.strings);
            self.pdftex_fail(c!(b"cannot open Type 1 font file for reading"), &[]);
        }
        self.t1_init_params(open_name_prefix);
        1
    }

    fn t1_include(&mut self) {
        loop {
            self.t1_getline();
            self.t1_scan_param();
            self.t1_putline();
            if self.external.c.t1_in_eexec != 0 {
                break;
            }
        }
        self.t1_start_eexec();
        loop {
            self.t1_getline();
            self.t1_scan_param();
            self.t1_putline();
            if !self.external.c.memory.strstr(self.external.c.t1_line_array, self.external.c.charstringname).is_null() || {
                let value = self.external.c.memory.strlen(c!(b"/Subrs"));
                self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/Subrs"), value) == 0
            } {
                break;
            }
        }
        self.external.c.t1_cs = 1;
        loop {
            self.t1_getline();
            self.t1_putline();
            if self.str_suffix(self.external.c.t1_line_array, self.external.c.t1_line_ptr, c!(b"mark currentfile closefile")) != 0 {
                break;
            }
        }
        self.t1_stop_eexec();
        self.external.c.t1_length3 = 0;
    }

    fn check_cs_token_pair(&mut self) -> Ptr<Ptr<i8>> {
        let mut p: Ptr<Ptr<i8>> = self.external.c.cs_token_pairs_list.cast::<Ptr<i8>>();
        while !self.external.c.memory.get(p).is_null() {
            let value = self.external.c.memory.strlen(self.external.c.memory.get(p));
            if self.external.c.memory.strncmp(self.external.c.t1_buf_array, self.external.c.memory.get(p), value) == 0 && self.str_suffix(self.external.c.t1_buf_array, self.external.c.t1_buf_ptr, self.external.c.memory.get(p.at(1))) != 0 {
                return p;
            }
            p = p.at(1);
        }
        Ptr::null()
    }

    fn cs_store(&mut self, is_subr: i32) {
        let mut p: Ptr<i8> = Ptr::null();
        let mut ptr: Ptr<CsEntry> = Ptr::null();
        let mut subr: i32 = 0;
        p = self.external.c.t1_line_array;
        self.external.c.t1_buf_ptr = self.external.c.t1_buf_array;
        while self.external.c.memory.get(p) as i32 != b' ' as i32 {
            let old = p;
            p = old.at(1);
            let old_2 = self.external.c.t1_buf_ptr;
            self.external.c.t1_buf_ptr = old_2.at(1);
            self.external.c.memory.set(old_2, self.external.c.memory.get(old));
        }
        self.external.c.memory.set(self.external.c.t1_buf_ptr, 0);
        if is_subr != 0 {
            subr = self.t1_scan_num(p.at(1), Ptr::null()) as i32;
            if subr >= self.external.c.subr_size || subr < 0 {
                self.pdftex_fail(c!(b"Subrs array: entry index out of range (%i)"), &[subr.into()]);
            }
            ptr = self.external.c.subr_tab.at(subr);
        } else {
            let old_3 = self.external.c.cs_ptr;
            self.external.c.cs_ptr = old_3.at(1);
            ptr = old_3;
            if self.external.c.cs_ptr.since(self.external.c.cs_tab) > self.external.c.cs_size as i64 {
                self.pdftex_fail(c!(b"CharStrings dict: more entries than dict size (%i)"), &[self.external.c.cs_size.into()]);
            }
            if self.external.c.memory.strcmp(self.external.c.t1_buf_array.at(1), self.external.c.notdef) == 0 {
                self.external.c.memory.set(ptr.name(), self.external.c.notdef);
            } else {
                let value = self.external.c.memory.xstrdup(self.external.c.t1_buf_array.at(1));
                self.external.c.memory.set(ptr.name(), value);
            }
        }
        self.external.c.memory.bcopy(self.external.c.t1_line_array.at(self.external.c.cs_start).at(-4).cast::<Void>(), self.external.c.t1_buf_array.cast::<Void>(), (self.external.c.t1_cslen as i32 + 4) as u32 as u64);
        p = self.external.c.t1_line_array.at(self.external.c.cs_start).at(self.external.c.t1_cslen as i32);
        self.external.c.t1_buf_ptr = self.external.c.t1_buf_array.at(self.external.c.t1_cslen as i32).at(4);
        while self.external.c.memory.get(p) as i32 != 10 {
            let old_4 = p;
            p = old_4.at(1);
            let old_5 = self.external.c.t1_buf_ptr;
            self.external.c.t1_buf_ptr = old_5.at(1);
            self.external.c.memory.set(old_5, self.external.c.memory.get(old_4));
        }
        let old_6 = self.external.c.t1_buf_ptr;
        self.external.c.t1_buf_ptr = old_6.at(1);
        self.external.c.memory.set(old_6, 10);
        if is_subr != 0 && self.external.c.cs_token_pair.is_null() {
            self.external.c.cs_token_pair = self.check_cs_token_pair();
        }
        self.external.c.memory.set(ptr.len(), self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u16);
        self.external.c.memory.set(ptr.cslen(), self.external.c.t1_cslen);
        let value_2 = self.external.c.memory.xmalloc((self.external.c.memory.get(ptr.len()) as u64).wrapping_mul(1)).cast::<u8>();
        self.external.c.memory.set(ptr.data(), value_2);
        self.external.c.memory.bcopy(self.external.c.t1_buf_array.cast::<Void>(), self.external.c.memory.get(ptr.data()).cast::<Void>(), self.external.c.memory.get(ptr.len()) as u64);
        self.external.c.memory.set(ptr.valid(), 1);
    }

    fn cc_init(&mut self) {
        let mut i: i32 = 0;
        if self.external.c.is_cc_init != 0 {
            return;
        }
        i = 0;
        while i < 66 {
            self.external.c.memory.set(self.external.c.cc_tab.at(i).valid(), 0);
            i += 1;
        }
        self.external.c.memory.set(self.external.c.cc_tab.at(1).nargs(), 2);
        self.external.c.memory.set(self.external.c.cc_tab.at(1).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(1).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(1).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(3).nargs(), 2);
        self.external.c.memory.set(self.external.c.cc_tab.at(3).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(3).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(3).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(4).nargs(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(4).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(4).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(4).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(5).nargs(), 2);
        self.external.c.memory.set(self.external.c.cc_tab.at(5).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(5).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(5).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(6).nargs(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(6).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(6).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(6).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(7).nargs(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(7).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(7).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(7).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(8).nargs(), 6);
        self.external.c.memory.set(self.external.c.cc_tab.at(8).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(8).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(8).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(9).nargs(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(9).bottom(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(9).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(9).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(10).nargs(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(10).bottom(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(10).clear(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(10).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(11).nargs(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(11).bottom(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(11).clear(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(11).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(13).nargs(), 2);
        self.external.c.memory.set(self.external.c.cc_tab.at(13).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(13).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(13).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(14).nargs(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(14).bottom(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(14).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(14).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(21).nargs(), 2);
        self.external.c.memory.set(self.external.c.cc_tab.at(21).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(21).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(21).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(22).nargs(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(22).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(22).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(22).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(30).nargs(), 4);
        self.external.c.memory.set(self.external.c.cc_tab.at(30).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(30).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(30).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(31).nargs(), 4);
        self.external.c.memory.set(self.external.c.cc_tab.at(31).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(31).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(31).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(32).nargs(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(32).bottom(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(32).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(32).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(33).nargs(), 6);
        self.external.c.memory.set(self.external.c.cc_tab.at(33).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(33).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(33).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(34).nargs(), 6);
        self.external.c.memory.set(self.external.c.cc_tab.at(34).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(34).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(34).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(38).nargs(), 5);
        self.external.c.memory.set(self.external.c.cc_tab.at(38).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(38).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(38).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(39).nargs(), 4);
        self.external.c.memory.set(self.external.c.cc_tab.at(39).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(39).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(39).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(44).nargs(), 2);
        self.external.c.memory.set(self.external.c.cc_tab.at(44).bottom(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(44).clear(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(44).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(48).nargs(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(48).bottom(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(48).clear(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(48).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(49).nargs(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(49).bottom(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(49).clear(), 0);
        self.external.c.memory.set(self.external.c.cc_tab.at(49).valid(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(65).nargs(), 2);
        self.external.c.memory.set(self.external.c.cc_tab.at(65).bottom(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(65).clear(), 1);
        self.external.c.memory.set(self.external.c.cc_tab.at(65).valid(), 1);
        self.external.c.is_cc_init = 1;
    }

    fn cs_fail(&mut self, cs_name: Ptr<i8>, subr: i32, fmt: Ptr<i8>, arguments: &[Argument]) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        self.external.c.memory.vsprintf(buf, fmt, arguments);
        if cs_name.is_null() {
            self.pdftex_fail(c!(b"Subr (%i): %s"), &[subr.into(), buf.into()]);
        } else {
            self.pdftex_fail(c!(b"CharString (/%s): %s"), &[cs_name.into(), buf.into()]);
        }
    }

    fn append_cs_return(&mut self, ptr: Ptr<CsEntry>) {
        let frame = self.external.c.memory.enter();
        let cr = self.external.c.memory.local::<u16>(1);
        let mut i: i32 = 0;
        let mut p: Ptr<u8> = Ptr::null();
        let mut q: Ptr<u8> = Ptr::null();
        let mut data: Ptr<u8> = Ptr::null();
        let mut new_data: Ptr<u8> = Ptr::null();
        assert!(!ptr.is_null() && self.external.c.memory.get(ptr.valid()) != 0 && self.external.c.memory.get(ptr.used()) != 0);
        p = self.external.c.t1_buf_array.cast::<u8>();
        data = self.external.c.memory.get(ptr.data()).at(4);
        self.external.c.memory.set(cr, 4330);
        i = 0;
        while i < self.external.c.memory.get(ptr.cslen()) as i32 {
            let old = data;
            data = old.at(1);
            let old_2 = p;
            p = old_2.at(1);
            let value = self.cdecrypt(self.external.c.memory.get(old), cr);
            self.external.c.memory.set(old_2, value);
            i += 1;
        }
        self.external.c.memory.set(p, 11);
        new_data = self.external.c.memory.xmalloc(((self.external.c.memory.get(ptr.len()) as i32 + 1) as u64).wrapping_mul(1)).cast::<u8>();
        self.external.c.memory.bcopy(self.external.c.memory.get(ptr.data()).cast::<Void>(), new_data.cast::<Void>(), 4);
        p = new_data.at(4);
        q = self.external.c.t1_buf_array.cast::<u8>();
        self.external.c.memory.set(cr, 4330);
        i = 0;
        while i < self.external.c.memory.get(ptr.cslen()) as i32 + 1 {
            let old_3 = q;
            q = old_3.at(1);
            let old_4 = p;
            p = old_4.at(1);
            let value_2 = self.cencrypt(self.external.c.memory.get(old_3), cr);
            self.external.c.memory.set(old_4, value_2);
            i += 1;
        }
        self.external.c.memory.bcopy(self.external.c.memory.get(ptr.data()).at(4).at(self.external.c.memory.get(ptr.cslen()) as i32).cast::<Void>(), p.cast::<Void>(), (self.external.c.memory.get(ptr.len()) as i32 - self.external.c.memory.get(ptr.cslen()) as i32 - 4) as u64);
        if !self.external.c.memory.get(ptr.data()).is_null() {
            self.external.c.memory.free(self.external.c.memory.get(ptr.data()).cast::<Void>());
        }
        self.external.c.memory.set(ptr.data(), Ptr::null());
        self.external.c.memory.set(ptr.data(), new_data);
        self.external.c.memory.set(ptr.len(), self.external.c.memory.get(ptr.len()).wrapping_add(1));
        self.external.c.memory.set(ptr.cslen(), self.external.c.memory.get(ptr.cslen()).wrapping_add(1));
        self.external.c.memory.leave(frame);
    }

    fn cs_mark(&mut self, cs_name: Ptr<i8>, subr: i32) {
        let frame = self.external.c.memory.enter();
        let cr = self.external.c.memory.local::<u16>(1);
        let mut data: Ptr<u8> = Ptr::null();
        let mut i: i32 = 0;
        let mut b: i32 = 0;
        let mut cs_len: i32 = 0;
        let mut last_cmd: i32 = 0;
        let mut a: i32 = 0;
        let mut a1: i32 = 0;
        let mut a2: i32 = 0;
        let mut ptr: Ptr<CsEntry> = Ptr::null();
        let mut cc: Ptr<CcEntry> = Ptr::null();
        last_cmd = 0;
        if cs_name.is_null() {
            if subr >= self.external.c.subr_size || subr < 0 {
                self.pdftex_fail(c!(b"Subrs array: entry index out of range (%i)"), &[subr.into()]);
            }
            ptr = self.external.c.subr_tab.at(subr);
            if self.external.c.memory.get(ptr.valid()) == 0 {
                self.external.c.memory.leave(frame);
                return;
            }
        } else if !self.external.c.cs_notdef.is_null() && (cs_name == self.external.c.notdef || self.external.c.memory.strcmp(cs_name, self.external.c.notdef) == 0) {
            ptr = self.external.c.cs_notdef;
        } else {
            ptr = self.external.c.cs_tab;
            'repeat: while ptr < self.external.c.cs_ptr {
                if self.external.c.memory.strcmp(self.external.c.memory.get(ptr.name()), cs_name) == 0 {
                    break 'repeat;
                }
                ptr = ptr.at(1);
            }
            if ptr == self.external.c.cs_ptr {
                self.pdftex_warn(c!(b"glyph `%s' undefined"), &[cs_name.into()]);
                self.external.c.memory.leave(frame);
                return;
            }
            if self.external.c.memory.get(ptr.name()) == self.external.c.notdef {
                self.external.c.cs_notdef = ptr;
            }
        }
        if self.external.c.memory.get(ptr.valid()) == 0 || self.external.c.memory.get(ptr.used()) != 0 && !cs_name.is_null() {
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(ptr.used(), 1);
        self.external.c.memory.set(cr, 4330);
        cs_len = self.external.c.memory.get(ptr.cslen()) as i32;
        data = self.external.c.memory.get(ptr.data()).at(4);
        i = 0;
        while i < self.external.c.t1_lenIV as i32 {
            let old = data;
            data = old.at(1);
            self.cdecrypt(self.external.c.memory.get(old), cr);
            i += 1;
            cs_len -= 1;
        }
        'cs_error: {
            while cs_len > 0 {
                cs_len -= 1;
                let old_2 = data;
                data = old_2.at(1);
                b = self.cdecrypt(self.external.c.memory.get(old_2), cr) as i32;
                if b >= 32 {
                    if b <= 246 {
                        a = b - 139;
                    } else if b <= 250 {
                        cs_len -= 1;
                        let old_3 = data;
                        data = old_3.at(1);
                        a = (b - 247 << 8) + 108 + self.cdecrypt(self.external.c.memory.get(old_3), cr) as i32;
                    } else if b <= 254 {
                        cs_len -= 1;
                        let old_4 = data;
                        data = old_4.at(1);
                        a = -(b - 251 << 8) - 108 - self.cdecrypt(self.external.c.memory.get(old_4), cr) as i32;
                    } else {
                        cs_len -= 4;
                        let old_5 = data;
                        data = old_5.at(1);
                        a = (self.cdecrypt(self.external.c.memory.get(old_5), cr) as i32 & 255) << 24;
                        let old_6 = data;
                        data = old_6.at(1);
                        let value = (self.cdecrypt(self.external.c.memory.get(old_6), cr) as i32 & 255) << 16;
                        a |= value;
                        let old_7 = data;
                        data = old_7.at(1);
                        let value_2 = (self.cdecrypt(self.external.c.memory.get(old_7), cr) as i32 & 255) << 8;
                        a |= value_2;
                        let old_8 = data;
                        data = old_8.at(1);
                        let value_3 = (self.cdecrypt(self.external.c.memory.get(old_8), cr) as i32 & 255) << 0;
                        a |= value_3;
                    }
                    let old_9 = self.external.c.stack_ptr;
                    self.external.c.stack_ptr = old_9.at(1);
                    self.external.c.memory.set(old_9, a);
                } else {
                    if b == 12 {
                        let old_10 = data;
                        data = old_10.at(1);
                        b = self.cdecrypt(self.external.c.memory.get(old_10), cr) as i32 + 32;
                        cs_len -= 1;
                    }
                    if b >= 66 {
                        self.cs_fail(cs_name, subr, c!(b"command value out of range: %i"), &[b.into()]);
                        break 'cs_error;
                    }
                    cc = self.external.c.cc_tab.at(b);
                    if self.external.c.memory.get(cc.valid()) == 0 {
                        self.cs_fail(cs_name, subr, c!(b"command not valid: %i"), &[b.into()]);
                        break 'cs_error;
                    }
                    if self.external.c.memory.get(cc.bottom()) != 0 {
                        if self.external.c.stack_ptr.since(self.external.c.cc_stack) < self.external.c.memory.get(cc.nargs()) as i64 {
                            self.cs_fail(cs_name, subr, c!(b"less arguments on stack (%i) than required (%i)"), &[(self.external.c.stack_ptr.since(self.external.c.cc_stack) as i32).into(), (self.external.c.memory.get(cc.nargs()) as i32).into()]);
                        } else if self.external.c.stack_ptr.since(self.external.c.cc_stack) > self.external.c.memory.get(cc.nargs()) as i64 {
                            self.cs_fail(cs_name, subr, c!(b"more arguments on stack (%i) than required (%i)"), &[(self.external.c.stack_ptr.since(self.external.c.cc_stack) as i32).into(), (self.external.c.memory.get(cc.nargs()) as i32).into()]);
                        }
                    }
                    last_cmd = b;
                    match cc.since(self.external.c.cc_tab) {
                        10 => {
                            a1 = self.external.c.memory.get(self.external.c.stack_ptr.at(-1));
                            if self.external.c.stack_ptr.since(self.external.c.cc_stack) < 1 {
                                self.pdftex_fail(c!(b"CharString: invalid access (%i) to stack (%i entries)"), &[(1_i32).into(), (self.external.c.stack_ptr.since(self.external.c.cc_stack) as i32).into()]);
                                break 'cs_error;
                            }
                            self.external.c.stack_ptr = self.external.c.stack_ptr.at(-1);
                            self.cs_mark(Ptr::null(), a1);
                            if self.external.c.memory.get(self.external.c.subr_tab.at(a1).valid()) == 0 {
                                self.cs_fail(cs_name, subr, c!(b"cannot call subr (%i)"), &[a1.into()]);
                                break 'cs_error;
                            }
                        }
                        44 => {
                            if self.external.c.stack_ptr.since(self.external.c.cc_stack) < 2 {
                                self.pdftex_fail(c!(b"CharString: invalid access (%i) to stack (%i entries)"), &[(2_i32).into(), (self.external.c.stack_ptr.since(self.external.c.cc_stack) as i32).into()]);
                                break 'cs_error;
                            }
                            self.external.c.stack_ptr = self.external.c.stack_ptr.at(-2);
                            let old_11 = self.external.c.stack_ptr;
                            self.external.c.stack_ptr = old_11.at(1);
                            self.external.c.memory.set(old_11, 0);
                        }
                        48 => {
                            if self.external.c.memory.get(self.external.c.stack_ptr.at(-1)) == 3 {
                                self.external.c.cs_mark_lastargOtherSubr3 = self.external.c.memory.get(self.external.c.stack_ptr.at(-3));
                            }
                            a1 = self.external.c.memory.get(self.external.c.stack_ptr.at(-2)) + 2;
                            if self.external.c.stack_ptr.since(self.external.c.cc_stack) < a1 as i64 {
                                self.pdftex_fail(c!(b"CharString: invalid access (%i) to stack (%i entries)"), &[a1.into(), (self.external.c.stack_ptr.since(self.external.c.cc_stack) as i32).into()]);
                                break 'cs_error;
                            }
                            self.external.c.stack_ptr = self.external.c.stack_ptr.at(-a1);
                        }
                        49 => {
                            let old_12 = self.external.c.stack_ptr;
                            self.external.c.stack_ptr = old_12.at(1);
                            self.external.c.memory.set(old_12, self.external.c.cs_mark_lastargOtherSubr3);
                        }
                        38 => {
                            a1 = self.external.c.memory.get(self.external.c.cc_stack.at(3));
                            a2 = self.external.c.memory.get(self.external.c.cc_stack.at(4));
                            self.external.c.stack_ptr = self.external.c.cc_stack;
                            self.cs_mark(self.external.c.memory.get(self.external.c.standard_glyph_names.at(a1)), 0);
                            self.cs_mark(self.external.c.memory.get(self.external.c.standard_glyph_names.at(a2)), 0);
                            if !self.external.c.memory.get(self.external.c.fd_cur.gl_tree()).is_null() {
                                self.avl_probe(self.external.c.memory.get(self.external.c.fd_cur.gl_tree()), self.external.c.memory.get(self.external.c.standard_glyph_names.at(a1)).cast::<Void>());
                                self.avl_probe(self.external.c.memory.get(self.external.c.fd_cur.gl_tree()), self.external.c.memory.get(self.external.c.standard_glyph_names.at(a2)).cast::<Void>());
                            }
                        }
                        _ => {
                            if self.external.c.memory.get(cc.clear()) != 0 {
                                self.external.c.stack_ptr = self.external.c.cc_stack;
                            }
                        }
                    }
                }
            }
            if cs_name.is_null() && last_cmd != 11 {
                self.pdftex_warn(c!(b"last command in subr `%i' is not a RETURN; I will add it now but please consider fixing the font"), &[subr.into()]);
                self.append_cs_return(ptr);
            }
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.stack_ptr = self.external.c.cc_stack;
        self.external.c.memory.set(ptr.valid(), 0);
        self.external.c.memory.set(ptr.used(), 0);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn comp_t1_glyphs(&mut self, pa: Ptr<Void>, pb: Ptr<Void>, p: Ptr<Void>) -> i32 {
        self.external.c.memory.strcmp(self.external.c.memory.get(pa.cast::<Ptr<i8>>()), self.external.c.memory.get(pb.cast::<Ptr<i8>>()))
    }

    fn create_t1_glyph_tree(&mut self, glyph_names: Ptr<Ptr<i8>>) -> Ptr<AvlTable> {
        let mut i: i32 = 0;
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        self.external.c.create_t1_glyph_tree_gl_tree = self.avl_create(COMP_T1_GLYPHS, Ptr::null(), self.external.c.avl_xallocator);
        assert!(!self.external.c.create_t1_glyph_tree_gl_tree.is_null());
        i = 0;
        while i < 256 {
            if self.external.c.memory.get(glyph_names.at(i)) != self.external.c.notdef && self.avl_find(self.external.c.create_t1_glyph_tree_gl_tree, glyph_names.at(i).cast::<Void>()).cast::<Ptr<i8>>().is_null() {
                aa = self.avl_probe(self.external.c.create_t1_glyph_tree_gl_tree, glyph_names.at(i).cast::<Void>());
                assert!(!aa.is_null());
            }
            i += 1;
        }
        self.external.c.create_t1_glyph_tree_gl_tree
    }

    fn destroy_t1_glyph_tree(&mut self, gl_tree: Ptr<AvlTable>) {
        assert!(!gl_tree.is_null());
        self.avl_destroy(gl_tree, Function::NULL);
    }

    fn t1_subset_ascii_part(&mut self) {
        let frame = self.external.c.memory.enter();
        let glyph = self.external.c.memory.local::<Ptr<i8>>(1);
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut j: i32 = 0;
        let mut p: Ptr<i32> = Ptr::null();
        let mut gg: Ptr<Ptr<i8>> = Ptr::null();
        let mut glyph_names: Ptr<Ptr<i8>> = Ptr::null();
        let mut gl_tree: Ptr<AvlTable> = Ptr::null();
        let mut aa: Ptr<Ptr<Void>> = Ptr::null();
        assert!(!self.external.c.fd_cur.is_null());
        assert!(!self.external.c.memory.get(self.external.c.fd_cur.gl_tree()).is_null());
        self.t1_getline();
        while {
            let value = self.external.c.memory.strlen(c!(b"/Encoding"));
            self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/Encoding"), value) != 0
        } {
            self.t1_scan_param();
            let value_2 = self.external.c.memory.strlen(c!(b"/UniqueID"));
            if !(self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/UniqueID"), value_2) == 0 && {
                let value_3 = self.external.c.memory.strlen(self.external.c.t1_line_array);
                self.external.c.memory.strncmp(self.external.c.t1_line_array.at(value_3).at(-4), c!(b"def"), 3) == 0
            }) {
                self.t1_putline();
            }
            self.t1_getline();
        }
        glyph_names = self.t1_builtin_enc();
        self.external.c.memory.set(self.external.c.fd_cur.builtin_glyph_names(), glyph_names);
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).type_()) as i32 & 2 != 0 {
            assert!(self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).type_()) as i32 & 1 != 0);
            if !self.external.c.memory.get(self.external.c.fd_cur.tx_tree()).is_null() {
                self.avl_t_init(t, self.external.c.memory.get(self.external.c.fd_cur.tx_tree()));
                p = self.avl_t_first(t, self.external.c.memory.get(self.external.c.fd_cur.tx_tree())).cast::<i32>();
                while !p.is_null() {
                    if self.avl_find(self.external.c.memory.get(self.external.c.fd_cur.gl_tree()), self.external.c.memory.get(glyph_names.at(self.external.c.memory.get(p))).cast::<Void>()).cast::<i8>().is_null() {
                        let value_4 = self.external.c.memory.xstrdup(self.external.c.memory.get(glyph_names.at(self.external.c.memory.get(p))));
                        self.external.c.memory.set(glyph, value_4);
                        aa = self.avl_probe(self.external.c.memory.get(self.external.c.fd_cur.gl_tree()), self.external.c.memory.get(glyph).cast::<Void>());
                        assert!(!aa.is_null());
                    }
                    p = self.avl_t_next(t).cast::<i32>();
                }
            }
            self.make_subset_tag(self.external.c.fd_cur);
            assert!(self.external.c.t1_fontname_offset != 0);
            self.external.c.memory.strncpy(self.external.c.fb_array.at(self.external.c.t1_fontname_offset), self.external.c.memory.get(self.external.c.fd_cur.subset_tag()), 6);
        }
        if self.external.c.t1_encoding == 0 {
            self.t1_puts(c!(b"/Encoding StandardEncoding def\n"));
        } else {
            self.t1_puts(c!(b"/Encoding 256 array\n0 1 255 {1 index exch /.notdef put} for\n"));
            gl_tree = self.create_t1_glyph_tree(glyph_names);
            self.avl_t_init(t, self.external.c.memory.get(self.external.c.fd_cur.gl_tree()));
            j = 0;
            let value_5 = self.avl_t_first(t, self.external.c.memory.get(self.external.c.fd_cur.gl_tree())).cast::<i8>();
            self.external.c.memory.set(glyph, value_5);
            while !self.external.c.memory.get(glyph).is_null() {
                gg = self.avl_find(gl_tree, glyph.cast::<Void>()).cast::<Ptr<i8>>();
                if !gg.is_null() {
                    self.t1_printf(c!(b"dup %i /%s put\n"), &[(gg.since(glyph_names) as i32).into(), self.external.c.memory.get(gg).into()]);
                    j += 1;
                }
                let value_6 = self.avl_t_next(t).cast::<i8>();
                self.external.c.memory.set(glyph, value_6);
            }
            self.destroy_t1_glyph_tree(gl_tree);
            if j == 0 {
                self.t1_puts(c!(b"dup 0 /.notdef put\n"));
            }
            self.t1_puts(c!(b"readonly def\n"));
        }
        loop {
            self.t1_getline();
            self.t1_scan_param();
            let value_7 = self.external.c.memory.strlen(c!(b"/UniqueID"));
            if self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/UniqueID"), value_7) != 0 {
                self.t1_putline();
            }
            if self.external.c.t1_in_eexec != 0 {
                break;
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn cs_init(&mut self) {
        self.external.c.cs_tab = Ptr::null();
        self.external.c.cs_ptr = self.external.c.cs_tab;
        self.external.c.cs_dict_end = Ptr::null();
        self.external.c.cs_dict_start = self.external.c.cs_dict_end;
        self.external.c.cs_size_pos = 0;
        self.external.c.cs_size = self.external.c.cs_size_pos;
        self.external.c.cs_count = self.external.c.cs_size;
        self.external.c.cs_token_pair = Ptr::null();
        self.external.c.subr_tab = Ptr::null();
        self.external.c.subr_array_end = Ptr::null();
        self.external.c.subr_array_start = self.external.c.subr_array_end;
        self.external.c.subr_size_pos = 0;
        self.external.c.subr_size = self.external.c.subr_size_pos;
        self.external.c.subr_max = self.external.c.subr_size;
    }

    fn init_cs_entry(&mut self, cs: Ptr<CsEntry>) {
        self.external.c.memory.set(cs.data(), Ptr::null());
        self.external.c.memory.set(cs.name(), Ptr::null());
        self.external.c.memory.set(cs.len(), 0);
        self.external.c.memory.set(cs.cslen(), 0);
        self.external.c.memory.set(cs.used(), 0);
        self.external.c.memory.set(cs.valid(), 0);
    }

    fn t1_read_subrs(&mut self) {
        let mut i: i32 = 0;
        let mut s: i32 = 0;
        let mut ptr: Ptr<CsEntry> = Ptr::null();
        self.t1_getline();
        while !(!self.external.c.memory.strstr(self.external.c.t1_line_array, self.external.c.charstringname).is_null() || {
            let value = self.external.c.memory.strlen(c!(b"/Subrs"));
            self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/Subrs"), value) == 0
        }) {
            self.t1_scan_param();
            let value_2 = self.external.c.memory.strlen(c!(b"/UniqueID"));
            if self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/UniqueID"), value_2) != 0 {
                self.t1_putline();
            }
            self.t1_getline();
        }
        'found: loop {
            self.external.c.t1_cs = 1;
            self.external.c.t1_scan = 0;
            let value_3 = self.external.c.memory.strlen(c!(b"/Subrs"));
            if self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/Subrs"), value_3) != 0 {
                return;
            }
            self.external.c.subr_size_pos = self.external.c.memory.strlen(c!(b"/Subrs")).wrapping_add(1) as i32;
            self.external.c.subr_size = self.t1_scan_num(self.external.c.t1_line_array.at(self.external.c.subr_size_pos), Ptr::null()) as i32;
            if self.external.c.subr_size == 0 {
                while self.external.c.memory.strstr(self.external.c.t1_line_array, self.external.c.charstringname).is_null() {
                    self.t1_getline();
                }
                return;
            }
            self.external.c.subr_tab = self.external.c.memory.xmalloc((self.external.c.subr_size as u64).wrapping_mul(32)).cast::<CsEntry>();
            ptr = self.external.c.subr_tab;
            while ptr.since(self.external.c.subr_tab) < self.external.c.subr_size as i64 {
                self.init_cs_entry(ptr);
                ptr = ptr.at(1);
            }
            self.external.c.subr_array_start = self.external.c.memory.xstrdup(self.external.c.t1_line_array);
            self.t1_getline();
            while self.external.c.t1_cslen != 0 {
                self.cs_store(1);
                self.t1_getline();
            }
            i = 0;
            while i < self.external.c.subr_size && i < 4 {
                self.external.c.memory.set(self.external.c.subr_tab.at(i).used(), 1);
                i += 1;
            }
            s = 0;
            self.external.c.memory.set(self.external.c.t1_buf_array, 0);
            i = 0;
            'repeat: while i < 5 {
                if !self.external.c.memory.strstr(self.external.c.t1_line_array, self.external.c.charstringname).is_null() {
                    break 'repeat;
                }
                s = (s as i64 + self.external.c.t1_line_ptr.since(self.external.c.t1_line_array)) as i32;
                if self.external.c.t1_buf_array.is_null() {
                    self.external.c.t1_buf_limit = 16;
                    if s as u32 > self.external.c.t1_buf_limit as u32 {
                        self.external.c.t1_buf_limit = s as u64;
                    }
                    self.external.c.t1_buf_array = self.external.c.memory.xmalloc(self.external.c.t1_buf_limit.wrapping_mul(1)).cast::<i8>();
                    self.external.c.t1_buf_ptr = self.external.c.t1_buf_array;
                } else if (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) + s as i64) as u32 > self.external.c.t1_buf_limit as u32 {
                    self.external.c.last_ptr_index = self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64;
                    self.external.c.t1_buf_limit = self.external.c.t1_buf_limit.wrapping_mul(2);
                    if (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) + s as i64) as u32 > self.external.c.t1_buf_limit as u32 {
                        self.external.c.t1_buf_limit = (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) + s as i64) as u64;
                    }
                    if self.external.c.t1_buf_limit as u32 > 2147483647 {
                        self.pdftex_fail(c!(b"t1_buf_array exceeds size limit"), &[]);
                    }
                    self.external.c.t1_buf_array = self.external.c.memory.xrealloc(self.external.c.t1_buf_array.cast::<Void>(), self.external.c.t1_buf_limit.wrapping_mul(1)).cast::<i8>();
                    self.external.c.t1_buf_ptr = self.external.c.t1_buf_array.at(self.external.c.last_ptr_index);
                }
                self.external.c.memory.strcat(self.external.c.t1_buf_array, self.external.c.t1_line_array);
                self.t1_getline();
                i += 1;
            }
            self.external.c.subr_array_end = self.external.c.memory.xstrdup(self.external.c.t1_buf_array);
            if i == 5 {
                ptr = self.external.c.subr_tab;
                while ptr.since(self.external.c.subr_tab) < self.external.c.subr_size as i64 {
                    if self.external.c.memory.get(ptr.valid()) != 0 {
                        if !self.external.c.memory.get(ptr.data()).is_null() {
                            self.external.c.memory.free(self.external.c.memory.get(ptr.data()).cast::<Void>());
                        }
                        self.external.c.memory.set(ptr.data(), Ptr::null());
                    }
                    ptr = ptr.at(1);
                }
                if !self.external.c.subr_tab.is_null() {
                    self.external.c.memory.free(self.external.c.subr_tab.cast::<Void>());
                }
                self.external.c.subr_tab = Ptr::null();
                if !self.external.c.subr_array_start.is_null() {
                    self.external.c.memory.free(self.external.c.subr_array_start.cast::<Void>());
                }
                self.external.c.subr_array_start = Ptr::null();
                if !self.external.c.subr_array_end.is_null() {
                    self.external.c.memory.free(self.external.c.subr_array_end.cast::<Void>());
                }
                self.external.c.subr_array_end = Ptr::null();
                self.cs_init();
                self.external.c.t1_cs = 0;
                self.external.c.t1_synthetic = 1;
                while !(!self.external.c.memory.strstr(self.external.c.t1_line_array, self.external.c.charstringname).is_null() || {
                    let value_4 = self.external.c.memory.strlen(c!(b"/Subrs"));
                    self.external.c.memory.strncmp(self.external.c.t1_line_array, c!(b"/Subrs"), value_4) == 0
                }) {
                    self.t1_getline();
                }
                continue 'found;
            }
            break 'found;
        }
    }

    fn t1_flush_cs(&mut self, is_subr: i32) {
        let frame = self.external.c.memory.enter();
        let cr = self.external.c.memory.local::<u16>(1);
        let mut p: Ptr<i8> = Ptr::null();
        let mut r: Ptr<u8> = Ptr::null();
        let mut return_cs: Ptr<u8> = Ptr::null();
        let mut tab: Ptr<CsEntry> = Ptr::null();
        let mut end_tab: Ptr<CsEntry> = Ptr::null();
        let mut ptr: Ptr<CsEntry> = Ptr::null();
        let mut start_line: Ptr<i8> = Ptr::null();
        let mut line_end: Ptr<i8> = Ptr::null();
        let mut count: i32 = 0;
        let mut size_pos: i32 = 0;
        let mut cs_len: u16 = 0;
        if is_subr != 0 {
            start_line = self.external.c.subr_array_start;
            line_end = self.external.c.subr_array_end;
            size_pos = self.external.c.subr_size_pos;
            tab = self.external.c.subr_tab;
            count = self.external.c.subr_max + 1;
            end_tab = self.external.c.subr_tab.at(count);
        } else {
            start_line = self.external.c.cs_dict_start;
            line_end = self.external.c.cs_dict_end;
            size_pos = self.external.c.cs_size_pos;
            tab = self.external.c.cs_tab;
            end_tab = self.external.c.cs_ptr;
            count = self.external.c.cs_count;
        }
        self.external.c.t1_line_ptr = self.external.c.t1_line_array;
        p = start_line;
        while p.since(start_line) < size_pos as i64 {
            let old = p;
            p = old.at(1);
            let old_2 = self.external.c.t1_line_ptr;
            self.external.c.t1_line_ptr = old_2.at(1);
            self.external.c.memory.set(old_2, self.external.c.memory.get(old));
        }
        while self.external.c.memory.isdigit(self.external.c.memory.get(p) as u8 as i32) != 0 {
            p = p.at(1);
        }
        self.external.c.memory.sprintf(self.external.c.t1_line_ptr, c!(b"%u"), &[count.into()]);
        self.external.c.memory.strcat(self.external.c.t1_line_ptr, p);
        self.external.c.t1_line_ptr = self.eol(self.external.c.t1_line_array);
        self.t1_putline();
        if is_subr != 0 {
            self.external.c.memory.set(cr, 4330);
            cs_len = 0;
            return_cs = self.external.c.memory.xmalloc(((self.external.c.t1_lenIV as i32 + 1) as u64).wrapping_mul(1)).cast::<u8>();
            cs_len = 0;
            r = return_cs;
            while (cs_len as i32) < self.external.c.t1_lenIV as i32 {
                let value = self.cencrypt(0, cr);
                self.external.c.memory.set(r, value);
                cs_len = cs_len.wrapping_add(1);
                r = r.at(1);
            }
            let value_2 = self.cencrypt(11, cr);
            self.external.c.memory.set(r, value_2);
            cs_len = cs_len.wrapping_add(1);
        }
        ptr = tab;
        while ptr < end_tab {
            if self.external.c.memory.get(ptr.used()) != 0 {
                if is_subr != 0 {
                    self.external.c.memory.sprintf(self.external.c.t1_line_array, c!(b"dup %lu %u"), &[(ptr.since(tab) as u64).into(), (self.external.c.memory.get(ptr.cslen()) as i32).into()]);
                } else {
                    self.external.c.memory.sprintf(self.external.c.t1_line_array, c!(b"/%s %u"), &[self.external.c.memory.get(ptr.name()).into(), (self.external.c.memory.get(ptr.cslen()) as i32).into()]);
                }
                p = self.external.c.memory.index(self.external.c.t1_line_array, 0);
                self.external.c.memory.bcopy(self.external.c.memory.get(ptr.data()).cast::<Void>(), p.cast::<Void>(), self.external.c.memory.get(ptr.len()) as u64);
                self.external.c.t1_line_ptr = p.at(self.external.c.memory.get(ptr.len()) as i32);
                self.t1_putline();
            } else if is_subr != 0 {
                self.external.c.memory.sprintf(self.external.c.t1_line_array, c!(b"dup %lu %u%s "), &[(ptr.since(tab) as u64).into(), (cs_len as i32).into(), self.external.c.memory.get(self.external.c.cs_token_pair).into()]);
                p = self.external.c.memory.index(self.external.c.t1_line_array, 0);
                self.external.c.memory.bcopy(return_cs.cast::<Void>(), p.cast::<Void>(), cs_len as u64);
                self.external.c.t1_line_ptr = p.at(cs_len as i32);
                self.t1_putline();
                self.external.c.memory.sprintf(self.external.c.t1_line_array, c!(b" %s"), &[self.external.c.memory.get(self.external.c.cs_token_pair.at(1)).into()]);
                self.external.c.t1_line_ptr = self.eol(self.external.c.t1_line_array);
                self.t1_putline();
            }
            if !self.external.c.memory.get(ptr.data()).is_null() {
                self.external.c.memory.free(self.external.c.memory.get(ptr.data()).cast::<Void>());
            }
            self.external.c.memory.set(ptr.data(), Ptr::null());
            if self.external.c.memory.get(ptr.name()) != self.external.c.notdef {
                if !self.external.c.memory.get(ptr.name()).is_null() {
                    self.external.c.memory.free(self.external.c.memory.get(ptr.name()).cast::<Void>());
                }
                self.external.c.memory.set(ptr.name(), Ptr::null());
            }
            ptr = ptr.at(1);
        }
        self.external.c.memory.sprintf(self.external.c.t1_line_array, c!(b"%s"), &[line_end.into()]);
        self.external.c.t1_line_ptr = self.eol(self.external.c.t1_line_array);
        self.t1_putline();
        if is_subr != 0 {
            if !return_cs.is_null() {
                self.external.c.memory.free(return_cs.cast::<Void>());
            }
            return_cs = Ptr::null();
        }
        if !tab.is_null() {
            self.external.c.memory.free(tab.cast::<Void>());
        }
        tab = Ptr::null();
        if !start_line.is_null() {
            self.external.c.memory.free(start_line.cast::<Void>());
        }
        start_line = Ptr::null();
        if !line_end.is_null() {
            self.external.c.memory.free(line_end.cast::<Void>());
        }
        line_end = Ptr::null();
        self.external.c.memory.leave(frame);
    }

    fn t1_mark_glyphs(&mut self) {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<AvlTraverser>(1);
        let mut glyph: Ptr<i8> = Ptr::null();
        let mut ptr: Ptr<CsEntry> = Ptr::null();
        if self.external.c.t1_synthetic != 0 || self.external.c.memory.get(self.external.c.fd_cur.all_glyphs()) != 0 {
            if !self.external.c.cs_tab.is_null() {
                ptr = self.external.c.cs_tab;
                while ptr < self.external.c.cs_ptr {
                    if self.external.c.memory.get(ptr.valid()) != 0 {
                        self.external.c.memory.set(ptr.used(), 1);
                    }
                    ptr = ptr.at(1);
                }
            }
            if !self.external.c.subr_tab.is_null() {
                ptr = self.external.c.subr_tab;
                while ptr.since(self.external.c.subr_tab) < self.external.c.subr_size as i64 {
                    if self.external.c.memory.get(ptr.valid()) != 0 {
                        self.external.c.memory.set(ptr.used(), 1);
                    }
                    ptr = ptr.at(1);
                }
                self.external.c.subr_max = self.external.c.subr_size - 1;
            }
            self.external.c.memory.leave(frame);
            return;
        }
        self.cs_mark(self.external.c.notdef, 0);
        self.avl_t_init(t, self.external.c.memory.get(self.external.c.fd_cur.gl_tree()));
        glyph = self.avl_t_first(t, self.external.c.memory.get(self.external.c.fd_cur.gl_tree())).cast::<i8>();
        while !glyph.is_null() {
            self.cs_mark(glyph, 0);
            glyph = self.avl_t_next(t).cast::<i8>();
        }
        if !self.external.c.subr_tab.is_null() {
            self.external.c.subr_max = -1;
            ptr = self.external.c.subr_tab;
            while ptr.since(self.external.c.subr_tab) < self.external.c.subr_size as i64 {
                if self.external.c.memory.get(ptr.used()) != 0 && ptr.since(self.external.c.subr_tab) > self.external.c.subr_max as i64 {
                    self.external.c.subr_max = ptr.since(self.external.c.subr_tab) as i32;
                }
                ptr = ptr.at(1);
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn t1_check_unusual_charstring(&mut self) {
        let frame = self.external.c.memory.enter();
        let i = self.external.c.memory.local::<i32>(1);
        let value = self.external.c.memory.strstr(self.external.c.t1_line_array, self.external.c.charstringname);
        let value_2 = self.external.c.memory.strlen(self.external.c.charstringname);
        let p: Ptr<i8> = value.at(value_2);
        if self.external.c.memory.sscanf(p, c!(b"%i"), &[i.into()]) != 1 {
            self.external.c.memory.strcpy(self.external.c.t1_buf_array, self.external.c.t1_line_array);
            let value_3 = self.external.c.memory.index(self.external.c.t1_buf_array, 0);
            self.external.c.memory.set(value_3.at(-1), b' ' as i8);
            self.t1_getline();
            if self.external.c.t1_buf_array.is_null() {
                self.external.c.t1_buf_limit = 16;
                if self.external.c.memory.strlen(self.external.c.t1_line_array).wrapping_add(if !self.external.c.t1_buf_array.is_null() { self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1) } else { 0 }) as u32 > self.external.c.t1_buf_limit as u32 {
                    self.external.c.t1_buf_limit = self.external.c.memory.strlen(self.external.c.t1_line_array).wrapping_add(if !self.external.c.t1_buf_array.is_null() { self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1) } else { 0 });
                }
                self.external.c.t1_buf_array = self.external.c.memory.xmalloc(self.external.c.t1_buf_limit.wrapping_mul(1)).cast::<i8>();
                self.external.c.t1_buf_ptr = self.external.c.t1_buf_array;
            } else if (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64).wrapping_add(self.external.c.memory.strlen(self.external.c.t1_line_array).wrapping_add(if !self.external.c.t1_buf_array.is_null() { self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1) } else { 0 })) as u32 > self.external.c.t1_buf_limit as u32 {
                self.external.c.last_ptr_index = self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64;
                self.external.c.t1_buf_limit = self.external.c.t1_buf_limit.wrapping_mul(2);
                if (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64).wrapping_add(self.external.c.memory.strlen(self.external.c.t1_line_array).wrapping_add(if !self.external.c.t1_buf_array.is_null() { self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1) } else { 0 })) as u32 > self.external.c.t1_buf_limit as u32 {
                    self.external.c.t1_buf_limit = (self.external.c.t1_buf_ptr.since(self.external.c.t1_buf_array) as u64).wrapping_add(self.external.c.memory.strlen(self.external.c.t1_line_array).wrapping_add(if !self.external.c.t1_buf_array.is_null() { self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1) } else { 0 }));
                }
                if self.external.c.t1_buf_limit as u32 > 2147483647 {
                    self.pdftex_fail(c!(b"t1_buf_array exceeds size limit"), &[]);
                }
                self.external.c.t1_buf_array = self.external.c.memory.xrealloc(self.external.c.t1_buf_array.cast::<Void>(), self.external.c.t1_buf_limit.wrapping_mul(1)).cast::<i8>();
                self.external.c.t1_buf_ptr = self.external.c.t1_buf_array.at(self.external.c.last_ptr_index);
            }
            self.external.c.memory.strcat(self.external.c.t1_buf_array, self.external.c.t1_line_array);
            if self.external.c.t1_line_array.is_null() {
                self.external.c.t1_line_limit = 16;
                if self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1) as u32 > self.external.c.t1_line_limit as u32 {
                    self.external.c.t1_line_limit = self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1);
                }
                self.external.c.t1_line_array = self.external.c.memory.xmalloc(self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                self.external.c.t1_line_ptr = self.external.c.t1_line_array;
            } else if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as u64).wrapping_add(self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1)) as u32 > self.external.c.t1_line_limit as u32 {
                self.external.c.last_ptr_index = self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as u64;
                self.external.c.t1_line_limit = self.external.c.t1_line_limit.wrapping_mul(2);
                if (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as u64).wrapping_add(self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1)) as u32 > self.external.c.t1_line_limit as u32 {
                    self.external.c.t1_line_limit = (self.external.c.t1_line_ptr.since(self.external.c.t1_line_array) as u64).wrapping_add(self.external.c.memory.strlen(self.external.c.t1_buf_array).wrapping_add(1));
                }
                if self.external.c.t1_line_limit as u32 > 2147483647 {
                    self.pdftex_fail(c!(b"t1_line_array exceeds size limit"), &[]);
                }
                self.external.c.t1_line_array = self.external.c.memory.xrealloc(self.external.c.t1_line_array.cast::<Void>(), self.external.c.t1_line_limit.wrapping_mul(1)).cast::<i8>();
                self.external.c.t1_line_ptr = self.external.c.t1_line_array.at(self.external.c.last_ptr_index);
            }
            self.external.c.memory.strcpy(self.external.c.t1_line_array, self.external.c.t1_buf_array);
            self.external.c.t1_line_ptr = self.eol(self.external.c.t1_line_array);
        }
        self.external.c.memory.leave(frame);
    }

    fn t1_subset_charstrings(&mut self) {
        let mut ptr: Ptr<CsEntry> = Ptr::null();
        self.t1_check_unusual_charstring();
        let value = self.external.c.memory.strstr(self.external.c.t1_line_array, self.external.c.charstringname);
        let value_2 = self.external.c.memory.strlen(self.external.c.charstringname);
        self.external.c.cs_size_pos = (value.at(value_2).since(self.external.c.t1_line_array) + 1) as i32;
        self.external.c.cs_size = self.t1_scan_num(self.external.c.t1_line_array.at(self.external.c.cs_size_pos), Ptr::null()) as i32;
        self.external.c.cs_tab = self.external.c.memory.xmalloc((self.external.c.cs_size as u64).wrapping_mul(32)).cast::<CsEntry>();
        self.external.c.cs_ptr = self.external.c.cs_tab;
        ptr = self.external.c.cs_tab;
        while ptr.since(self.external.c.cs_tab) < self.external.c.cs_size as i64 {
            self.init_cs_entry(ptr);
            ptr = ptr.at(1);
        }
        self.external.c.cs_notdef = Ptr::null();
        self.external.c.cs_dict_start = self.external.c.memory.xstrdup(self.external.c.t1_line_array);
        self.t1_getline();
        while self.external.c.t1_cslen != 0 {
            self.cs_store(0);
            self.t1_getline();
        }
        self.external.c.cs_dict_end = self.external.c.memory.xstrdup(self.external.c.t1_line_array);
        self.t1_mark_glyphs();
        if !self.external.c.subr_tab.is_null() {
            if self.external.c.cs_token_pair.is_null() {
                self.pdftex_fail(c!(b"This Type 1 font uses mismatched subroutine begin/end token pairs."), &[]);
            }
            self.t1_flush_cs(1);
        }
        self.external.c.cs_count = 0;
        ptr = self.external.c.cs_tab;
        while ptr < self.external.c.cs_ptr {
            if self.external.c.memory.get(ptr.used()) != 0 {
                self.external.c.cs_count += 1;
            }
            ptr = ptr.at(1);
        }
        self.t1_flush_cs(0);
    }

    fn t1_subset_end(&mut self) {
        if self.external.c.t1_synthetic != 0 {
            while self.external.c.memory.strstr(self.external.c.t1_line_array, c!(b"definefont")).is_null() {
                self.t1_getline();
                self.t1_putline();
            }
            while self.str_suffix(self.external.c.t1_line_array, self.external.c.t1_line_ptr, c!(b"mark currentfile closefile")) == 0 {
                self.t1_getline();
            }
            self.t1_putline();
        } else {
            while self.str_suffix(self.external.c.t1_line_array, self.external.c.t1_line_ptr, c!(b"mark currentfile closefile")) == 0 {
                self.t1_getline();
                self.t1_putline();
            }
        }
        self.t1_stop_eexec();
        self.external.c.t1_length3 = 0;
    }

    pub(crate) fn writet1(&mut self, fd: Ptr<FdEntry>) {
        self.external.c.fd_cur = fd;
        assert!(!self.external.c.memory.get(self.external.c.fd_cur.fm()).is_null());
        assert!(self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 16 != 0);
        assert!(self.external.c.memory.get(self.external.c.memory.get(fd.fm()).type_()) as i32 & 1 != 0);
        self.external.c.t1_save_offset = 0;
        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.fd_cur.fm()).type_()) as i32 & 2 == 0 {
            let value = self.t1_open_fontfile(c!(b"<<"));
            self.external.c.memory.set(fd.ff_found(), value);
            if value == 0 {
                return;
            }
            self.t1_include();
            self.t1_close_font_file(c!(b">>"));
            return;
        }
        let value_2 = self.t1_open_fontfile(c!(b"<"));
        self.external.c.memory.set(fd.ff_found(), value_2);
        if value_2 == 0 {
            return;
        }
        self.t1_subset_ascii_part();
        self.t1_start_eexec();
        self.cc_init();
        self.cs_init();
        self.t1_read_subrs();
        self.t1_subset_charstrings();
        self.t1_subset_end();
        self.t1_close_font_file(c!(b">"));
    }

    pub(crate) fn t1_free(&mut self) {
        if !self.external.c.t1_line_array.is_null() {
            self.external.c.memory.free(self.external.c.t1_line_array.cast::<Void>());
        }
        self.external.c.t1_line_array = Ptr::null();
        if !self.external.c.t1_buf_array.is_null() {
            self.external.c.memory.free(self.external.c.t1_buf_array.cast::<Void>());
        }
        self.external.c.t1_buf_array = Ptr::null();
    }
}
