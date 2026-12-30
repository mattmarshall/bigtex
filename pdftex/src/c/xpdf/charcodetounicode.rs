//! From `CharCodeToUnicode`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn CharCodeToUnicodeCache_delete(&mut self, object: Ptr<CharCodeToUnicodeCache>) {
        if !object.is_null() {
            self.CharCodeToUnicodeCache_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn CharCodeToUnicodeCache_new(&mut self, sizeA: i32) -> Ptr<CharCodeToUnicodeCache> {
        let made: Ptr<CharCodeToUnicodeCache> = self.external.c.memory.malloc(16).cast::<CharCodeToUnicodeCache>();
        self.CharCodeToUnicodeCache_init(made, sizeA);
        made
    }

    fn CharCodeToUnicodeCache_drop(&mut self, this: Ptr<CharCodeToUnicodeCache>) {
        let mut i: i32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.size()) {
            if !self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(i)).is_null() {
                self.CharCodeToUnicode_decRefCnt(self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(i)));
            }
            i += 1;
        }
        self.gfree(self.external.c.memory.get(this.cache()).cast::<Void>());
    }

    fn CharCodeToUnicodeCache_init(&mut self, this: Ptr<CharCodeToUnicodeCache>, sizeA: i32) {
        let mut i: i32 = 0;
        self.external.c.memory.set(this.size(), sizeA);
        let value = self.gmallocn(self.external.c.memory.get(this.size()), 8).cast::<Ptr<CharCodeToUnicode>>();
        self.external.c.memory.set(this.cache(), value);
        i = 0;
        while i < self.external.c.memory.get(this.size()) {
            self.external.c.memory.set(self.external.c.memory.get(this.cache()).at(i), Ptr::null());
            i += 1;
        }
    }

    pub(crate) fn CharCodeToUnicode_decRefCnt(&mut self, this: Ptr<CharCodeToUnicode>) {
        let mut done: i32 = 0;
        self.external.c.memory.set(this.refCnt(), self.external.c.memory.get(this.refCnt()) - 1);
        done = i32::from(self.external.c.memory.get(this.refCnt()) == 0);
        if done != 0 {
            self.CharCodeToUnicode_delete(this);
        }
    }

    pub(crate) fn CharCodeToUnicode_delete(&mut self, object: Ptr<CharCodeToUnicode>) {
        if !object.is_null() {
            self.CharCodeToUnicode_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn CharCodeToUnicode_make8BitToUnicode(&mut self, toUnicode: Ptr<u32>) -> Ptr<CharCodeToUnicode> {
        self.CharCodeToUnicode_new_3(Ptr::null(), toUnicode, 256, 1, Ptr::null(), 0, 0)
    }

    pub(crate) fn CharCodeToUnicode_mapToUnicode(&mut self, this: Ptr<CharCodeToUnicode>, c: u32, u: Ptr<u32>, size: i32) -> i32 {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if self.external.c.memory.get(this.map()).is_null() {
            self.external.c.memory.set(u, c);
            return 1;
        }
        if c >= self.external.c.memory.get(this.mapLen()) {
            return 0;
        }
        if self.external.c.memory.get(self.external.c.memory.get(this.map()).at(c)) != 0 {
            self.external.c.memory.set(u, self.external.c.memory.get(self.external.c.memory.get(this.map()).at(c)));
            return 1;
        }
        i = 0;
        while i < self.external.c.memory.get(this.sMapLen()) {
            if self.external.c.memory.get(self.external.c.memory.get(this.sMap()).at(i).c()) == c {
                j = 0;
                while j < self.external.c.memory.get(self.external.c.memory.get(this.sMap()).at(i).len()) && j < size {
                    self.external.c.memory.set(u.at(j), self.external.c.memory.get(self.external.c.memory.get(this.sMap()).at(i).u().at(j)));
                    j += 1;
                }
                return j;
            }
            i += 1;
        }
        0
    }

    pub(crate) fn CharCodeToUnicode_setMapping(&mut self, this: Ptr<CharCodeToUnicode>, c: u32, u: Ptr<u32>, len: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if self.external.c.memory.get(this.map()).is_null() {
            return;
        }
        if len == 1 {
            self.external.c.memory.set(self.external.c.memory.get(this.map()).at(c), self.external.c.memory.get(u));
        } else {
            i = 0;
            'repeat: while i < self.external.c.memory.get(this.sMapLen()) {
                if self.external.c.memory.get(self.external.c.memory.get(this.sMap()).at(i).c()) == c {
                    break 'repeat;
                }
                i += 1;
            }
            if i == self.external.c.memory.get(this.sMapLen()) {
                if self.external.c.memory.get(this.sMapLen()) == self.external.c.memory.get(this.sMapSize()) {
                    self.external.c.memory.set(this.sMapSize(), self.external.c.memory.get(this.sMapSize()) + 8);
                    let value = self.greallocn(self.external.c.memory.get(this.sMap()).cast::<Void>(), self.external.c.memory.get(this.sMapSize()), 40).cast::<CharCodeToUnicodeString>();
                    self.external.c.memory.set(this.sMap(), value);
                }
                self.external.c.memory.set(this.sMapLen(), self.external.c.memory.get(this.sMapLen()) + 1);
            }
            self.external.c.memory.set(self.external.c.memory.get(this.map()).at(c), 0);
            self.external.c.memory.set(self.external.c.memory.get(this.sMap()).at(i).c(), c);
            self.external.c.memory.set(self.external.c.memory.get(this.sMap()).at(i).len(), len);
            j = 0;
            while j < len && j < 8 {
                self.external.c.memory.set(self.external.c.memory.get(this.sMap()).at(i).u().at(j), self.external.c.memory.get(u.at(j)));
                j += 1;
            }
        }
    }

    pub(crate) fn CharCodeToUnicode_makeIdentityMapping(&mut self) -> Ptr<CharCodeToUnicode> {
        self.CharCodeToUnicode_new()
    }

    pub(crate) fn CharCodeToUnicode_isIdentity(&mut self, this: Ptr<CharCodeToUnicode>) -> i32 {
        i32::from(self.external.c.memory.get(this.map()).is_null())
    }

    pub(crate) fn CharCodeToUnicode_getLength(&mut self, this: Ptr<CharCodeToUnicode>) -> u32 {
        self.external.c.memory.get(this.mapLen())
    }

    fn CharCodeToUnicode_drop(&mut self, this: Ptr<CharCodeToUnicode>) {
        if !self.external.c.memory.get(this.tag()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.tag()));
        }
        self.gfree(self.external.c.memory.get(this.map()).cast::<Void>());
        self.gfree(self.external.c.memory.get(this.sMap()).cast::<Void>());
    }

    fn CharCodeToUnicode_new_3(&mut self, tagA: Ptr<GString>, mapA: Ptr<u32>, mapLenA: u32, copyMap: i32, sMapA: Ptr<CharCodeToUnicodeString>, sMapLenA: i32, sMapSizeA: i32) -> Ptr<CharCodeToUnicode> {
        let made: Ptr<CharCodeToUnicode> = self.external.c.memory.malloc(48).cast::<CharCodeToUnicode>();
        self.CharCodeToUnicode_init_3(made, tagA, mapA, mapLenA, copyMap, sMapA, sMapLenA, sMapSizeA);
        made
    }

    pub(crate) fn CharCodeToUnicode_mergeCMap(&mut self, this: Ptr<CharCodeToUnicode>, buf: Ptr<GString>, nBits: i32) {
        let frame = self.external.c.memory.enter();
        let idx = self.external.c.memory.local::<GStringIndex>(1);
        self.external.c.memory.set(idx.s(), buf);
        self.external.c.memory.set(idx.i(), 0);
        self.CharCodeToUnicode_parseCMap1(this, GET_CHAR_FROM_GSTRING, idx.cast::<Void>(), nBits);
        self.external.c.memory.leave(frame);
    }

    pub(crate) fn CharCodeToUnicode_parseCMap(&mut self, buf: Ptr<GString>, nBits: i32) -> Ptr<CharCodeToUnicode> {
        let frame = self.external.c.memory.enter();
        let idx = self.external.c.memory.local::<GStringIndex>(1);
        let mut ctu: Ptr<CharCodeToUnicode> = Ptr::null();
        ctu = self.CharCodeToUnicode_new_2(Ptr::null());
        self.external.c.memory.set(idx.s(), buf);
        self.external.c.memory.set(idx.i(), 0);
        if self.CharCodeToUnicode_parseCMap1(ctu, GET_CHAR_FROM_GSTRING, idx.cast::<Void>(), nBits) == 0 {
            self.CharCodeToUnicode_delete(ctu);
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        let result_2 = ctu;
        self.external.c.memory.leave(frame);
        result_2
    }

    pub(crate) fn CharCodeToUnicodeCache_getCharCodeToUnicode(&mut self, this: Ptr<CharCodeToUnicodeCache>, tag: Ptr<GString>) -> Ptr<CharCodeToUnicode> {
        let mut ctu: Ptr<CharCodeToUnicode> = Ptr::null();
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if !self.external.c.memory.get(self.external.c.memory.get(this.cache())).is_null() && self.CharCodeToUnicode_match(self.external.c.memory.get(self.external.c.memory.get(this.cache())), tag) != 0 {
            self.CharCodeToUnicode_incRefCnt(self.external.c.memory.get(self.external.c.memory.get(this.cache())));
            return self.external.c.memory.get(self.external.c.memory.get(this.cache()));
        }
        i = 1;
        while i < self.external.c.memory.get(this.size()) {
            if !self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(i)).is_null() && self.CharCodeToUnicode_match(self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(i)), tag) != 0 {
                ctu = self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(i));
                j = i;
                while j >= 1 {
                    self.external.c.memory.set(self.external.c.memory.get(this.cache()).at(j), self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(j - 1)));
                    j -= 1;
                }
                self.external.c.memory.set(self.external.c.memory.get(this.cache()), ctu);
                self.CharCodeToUnicode_incRefCnt(ctu);
                return ctu;
            }
            i += 1;
        }
        Ptr::null()
    }

    pub(crate) fn CharCodeToUnicode_parseUnicodeToUnicode(&mut self, fileName: Ptr<GString>) -> Ptr<CharCodeToUnicode> {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        let u0 = self.external.c.memory.local::<u32>(1);
        let uBuf = self.external.c.memory.local::<u32>(8);
        let mut f: Ptr<IoFile> = Ptr::null();
        let mut mapA: Ptr<u32> = Ptr::null();
        let mut sMapA: Ptr<CharCodeToUnicodeString> = Ptr::null();
        let mut size: u32 = 0;
        let mut oldSize: u32 = 0;
        let mut len: u32 = 0;
        let mut sMapSizeA: u32 = 0;
        let mut sMapLenA: u32 = 0;
        let mut tok: Ptr<i8> = Ptr::null();
        let mut ctu: Ptr<CharCodeToUnicode> = Ptr::null();
        let mut line: i32 = 0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        let value = self.GString_getCString(fileName);
        f = self.openFile(value, c!(b"r"));
        if f.is_null() {
            self.c_error(1, -1, c!(b"Couldn't open unicodeToUnicode file '{0:t}'"), &[fileName.into()]);
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        size = 4096;
        mapA = self.gmallocn(size as i32, 4).cast::<u32>();
        self.external.c.memory.memset(mapA.cast::<Void>(), 0, (size as u64).wrapping_mul(4));
        len = 0;
        sMapA = Ptr::null();
        sMapLenA = 0;
        sMapSizeA = sMapLenA;
        line = 0;
        while !self.getLine(buf, 256, f).is_null() {
            line += 1;
            tok = self.external.c.memory.strtok(buf, c!(b" \t\r\n"));
            if tok.is_null() || {
                let value_2 = self.external.c.memory.strlen(tok) as i32;
                self.parseHex(tok, value_2, u0) == 0
            } {
                self.c_error(0, -1, c!(b"Bad line ({0:d}) in unicodeToUnicode file '{1:t}'"), &[line.into(), fileName.into()]);
                continue;
            }
            n = 0;
            while n < 8 {
                tok = self.external.c.memory.strtok(Ptr::null(), c!(b" \t\r\n"));
                if tok.is_null() {
                    break;
                }
                let value_3 = self.external.c.memory.strlen(tok) as i32;
                if self.parseHex(tok, value_3, uBuf.at(n)) == 0 {
                    self.c_error(0, -1, c!(b"Bad line ({0:d}) in unicodeToUnicode file '{1:t}'"), &[line.into(), fileName.into()]);
                    break;
                }
                n += 1;
            }
            if n < 1 {
                self.c_error(0, -1, c!(b"Bad line ({0:d}) in unicodeToUnicode file '{1:t}'"), &[line.into(), fileName.into()]);
                continue;
            }
            if self.external.c.memory.get(u0) >= size {
                oldSize = size;
                while self.external.c.memory.get(u0) >= size {
                    size = size.wrapping_mul(2);
                }
                mapA = self.greallocn(mapA.cast::<Void>(), size as i32, 4).cast::<u32>();
                self.external.c.memory.memset(mapA.at(oldSize).cast::<Void>(), 0, (size.wrapping_sub(oldSize) as u64).wrapping_mul(4));
            }
            if n == 1 {
                self.external.c.memory.set(mapA.at(self.external.c.memory.get(u0)), self.external.c.memory.get(uBuf));
            } else {
                self.external.c.memory.set(mapA.at(self.external.c.memory.get(u0)), 0);
                if sMapLenA == sMapSizeA {
                    sMapSizeA = sMapSizeA.wrapping_add(16);
                    sMapA = self.greallocn(sMapA.cast::<Void>(), sMapSizeA as i32, 40).cast::<CharCodeToUnicodeString>();
                }
                self.external.c.memory.set(sMapA.at(sMapLenA).c(), self.external.c.memory.get(u0));
                i = 0;
                while i < n {
                    self.external.c.memory.set(sMapA.at(sMapLenA).u().at(i), self.external.c.memory.get(uBuf.at(i)));
                    i += 1;
                }
                self.external.c.memory.set(sMapA.at(sMapLenA).len(), n);
                sMapLenA = sMapLenA.wrapping_add(1);
            }
            if self.external.c.memory.get(u0) >= len {
                len = self.external.c.memory.get(u0).wrapping_add(1);
            }
        }
        self.external.c.memory.fclose(f);
        let value_4 = self.GString_copy(fileName);
        ctu = self.CharCodeToUnicode_new_3(value_4, mapA, len, 1, sMapA, sMapLenA as i32, sMapSizeA as i32);
        self.gfree(mapA.cast::<Void>());
        let result_2 = ctu;
        self.external.c.memory.leave(frame);
        result_2
    }

    pub(crate) fn CharCodeToUnicodeCache_add(&mut self, this: Ptr<CharCodeToUnicodeCache>, ctu: Ptr<CharCodeToUnicode>) {
        let mut i: i32 = 0;
        if !self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(self.external.c.memory.get(this.size()) - 1)).is_null() {
            self.CharCodeToUnicode_decRefCnt(self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(self.external.c.memory.get(this.size()) - 1)));
        }
        i = self.external.c.memory.get(this.size()) - 1;
        while i >= 1 {
            self.external.c.memory.set(self.external.c.memory.get(this.cache()).at(i), self.external.c.memory.get(self.external.c.memory.get(this.cache()).at(i - 1)));
            i -= 1;
        }
        self.external.c.memory.set(self.external.c.memory.get(this.cache()), ctu);
        self.CharCodeToUnicode_incRefCnt(ctu);
    }

    pub(crate) fn CharCodeToUnicode_make16BitToUnicode(&mut self, toUnicode: Ptr<u32>) -> Ptr<CharCodeToUnicode> {
        self.CharCodeToUnicode_new_3(Ptr::null(), toUnicode, 65536, 1, Ptr::null(), 0, 0)
    }

    fn CharCodeToUnicode_new(&mut self) -> Ptr<CharCodeToUnicode> {
        let made: Ptr<CharCodeToUnicode> = self.external.c.memory.malloc(48).cast::<CharCodeToUnicode>();
        self.CharCodeToUnicode_init(made);
        made
    }

    pub(crate) fn CharCodeToUnicode_parseCIDToUnicode(&mut self, fileName: Ptr<GString>, collection: Ptr<GString>) -> Ptr<CharCodeToUnicode> {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(64);
        let u = self.external.c.memory.local::<u32>(1);
        let mut f: Ptr<IoFile> = Ptr::null();
        let mut mapA: Ptr<u32> = Ptr::null();
        let mut size: u32 = 0;
        let mut mapLenA: u32 = 0;
        let mut ctu: Ptr<CharCodeToUnicode> = Ptr::null();
        let value = self.GString_getCString(fileName);
        f = self.openFile(value, c!(b"r"));
        if f.is_null() {
            self.c_error(1, -1, c!(b"Couldn't open cidToUnicode file '{0:t}'"), &[fileName.into()]);
            let result = Ptr::null();
            self.external.c.memory.leave(frame);
            return result;
        }
        size = 32768;
        mapA = self.gmallocn(size as i32, 4).cast::<u32>();
        mapLenA = 0;
        while !self.getLine(buf, 64, f).is_null() {
            if mapLenA == size {
                size = size.wrapping_mul(2);
                mapA = self.greallocn(mapA.cast::<Void>(), size as i32, 4).cast::<u32>();
            }
            if self.external.c.memory.sscanf(buf, c!(b"%x"), &[u.into()]) == 1 {
                self.external.c.memory.set(mapA.at(mapLenA), self.external.c.memory.get(u));
            } else {
                self.c_error(0, -1, c!(b"Bad line ({0:d}) in cidToUnicode file '{1:t}'"), &[(mapLenA.wrapping_add(1) as i32).into(), fileName.into()]);
                self.external.c.memory.set(mapA.at(mapLenA), 0);
            }
            mapLenA = mapLenA.wrapping_add(1);
        }
        self.external.c.memory.fclose(f);
        let value_2 = self.GString_copy(collection);
        ctu = self.CharCodeToUnicode_new_3(value_2, mapA, mapLenA, 1, Ptr::null(), 0, 0);
        self.gfree(mapA.cast::<Void>());
        let result_2 = ctu;
        self.external.c.memory.leave(frame);
        result_2
    }

    fn CharCodeToUnicode_init_3(&mut self, this: Ptr<CharCodeToUnicode>, tagA: Ptr<GString>, mapA: Ptr<u32>, mapLenA: u32, copyMap: i32, sMapA: Ptr<CharCodeToUnicodeString>, sMapLenA: i32, sMapSizeA: i32) {
        self.external.c.memory.set(this.tag(), tagA);
        self.external.c.memory.set(this.mapLen(), mapLenA);
        if copyMap != 0 {
            let value = self.gmallocn(self.external.c.memory.get(this.mapLen()) as i32, 4).cast::<u32>();
            self.external.c.memory.set(this.map(), value);
            self.external.c.memory.memcpy(self.external.c.memory.get(this.map()).cast::<Void>(), mapA.cast::<Void>(), (self.external.c.memory.get(this.mapLen()) as u64).wrapping_mul(4));
        } else {
            self.external.c.memory.set(this.map(), mapA);
        }
        self.external.c.memory.set(this.sMap(), sMapA);
        self.external.c.memory.set(this.sMapLen(), sMapLenA);
        self.external.c.memory.set(this.sMapSize(), sMapSizeA);
        self.external.c.memory.set(this.refCnt(), 1);
    }

    pub(crate) fn getCharFromGString(&mut self, data: Ptr<Void>) -> i32 {
        let idx: Ptr<GStringIndex> = data.cast::<GStringIndex>();
        if self.external.c.memory.get(idx.i()) >= self.GString_getLength(self.external.c.memory.get(idx.s())) {
            return -1;
        }
        let old = self.external.c.memory.get(idx.i());
        self.external.c.memory.set(idx.i(), old + 1);
        self.GString_getChar(self.external.c.memory.get(idx.s()), old) as i32 & 255
    }

    fn CharCodeToUnicode_parseCMap1(&mut self, this: Ptr<CharCodeToUnicode>, getCharFunc: Function, data: Ptr<Void>, nBits: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let tok1 = self.external.c.memory.local::<i8>(256);
        let tok2 = self.external.c.memory.local::<i8>(256);
        let tok3 = self.external.c.memory.local::<i8>(256);
        let n1 = self.external.c.memory.local::<i32>(1);
        let n2 = self.external.c.memory.local::<i32>(1);
        let n3 = self.external.c.memory.local::<i32>(1);
        let code1 = self.external.c.memory.local::<u32>(1);
        let code2 = self.external.c.memory.local::<u32>(1);
        let mut pst: Ptr<PSTokenizer> = Ptr::null();
        let mut i: u32 = 0;
        let mut maxCode: u32 = 0;
        let mut name: Ptr<GString> = Ptr::null();
        let mut f: Ptr<IoFile> = Ptr::null();
        let mut ok: i32 = 0;
        ok = 0;
        maxCode = if nBits == 8 { 255 } else { if nBits == 16 { 65535 } else { 4294967295 } };
        pst = self.PSTokenizer_new(getCharFunc, data);
        self.PSTokenizer_getToken(pst, tok1, 256, n1);
        while self.PSTokenizer_getToken(pst, tok2, 256, n2) != 0 {
            if self.external.c.memory.strcmp(tok2, c!(b"usecmap")) == 0 {
                if self.external.c.memory.get(tok1) as i32 == b'/' as i32 {
                    name = self.GString_new_2(tok1.at(1));
                    f = self.GlobalParams_findToUnicodeFile(self.external.c.globalParams, name);
                    if !f.is_null() {
                        if self.CharCodeToUnicode_parseCMap1(this, CHAR_CODE_TO_UNICODE_GET_CHAR_FROM_FILE, f.cast::<Void>(), nBits) != 0 {
                            ok = 1;
                        }
                        self.external.c.memory.fclose(f);
                    } else {
                        self.c_error(1, -1, c!(b"Couldn't find ToUnicode CMap file for '{1:t}'"), &[name.into()]);
                    }
                    self.GString_delete(name);
                }
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else if self.external.c.memory.strcmp(tok2, c!(b"beginbfchar")) == 0 {
                while self.PSTokenizer_getToken(pst, tok1, 256, n1) != 0 {
                    if self.external.c.memory.strcmp(tok1, c!(b"endbfchar")) == 0 {
                        break;
                    }
                    if self.PSTokenizer_getToken(pst, tok2, 256, n2) == 0 || self.external.c.memory.strcmp(tok2, c!(b"endbfchar")) == 0 {
                        self.c_error(0, -1, c!(b"Illegal entry in bfchar block in ToUnicode CMap"), &[]);
                        break;
                    }
                    if !(self.external.c.memory.get(tok1) as i32 == b'<' as i32 && self.external.c.memory.get(tok1.at(self.external.c.memory.get(n1) - 1)) as i32 == b'>' as i32 && self.external.c.memory.get(tok2) as i32 == b'<' as i32 && self.external.c.memory.get(tok2.at(self.external.c.memory.get(n2) - 1)) as i32 == b'>' as i32) {
                        self.c_error(0, -1, c!(b"Illegal entry in bfchar block in ToUnicode CMap"), &[]);
                        continue;
                    }
                    self.external.c.memory.set(tok2.at(self.external.c.memory.get(n2) - 1), b'\0' as i8);
                    self.external.c.memory.set(tok1.at(self.external.c.memory.get(n1) - 1), b'\0' as i8);
                    if self.parseHex(tok1.at(1), self.external.c.memory.get(n1) - 2, code1) == 0 {
                        self.c_error(0, -1, c!(b"Illegal entry in bfchar block in ToUnicode CMap"), &[]);
                        continue;
                    }
                    if self.external.c.memory.get(code1) > maxCode {
                        self.c_error(0, -1, c!(b"Invalid entry in bfchar block in ToUnicode CMap"), &[]);
                    }
                    self.CharCodeToUnicode_addMapping(this, self.external.c.memory.get(code1), tok2.at(1), self.external.c.memory.get(n2) - 2, 0);
                    ok = 1;
                }
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else if self.external.c.memory.strcmp(tok2, c!(b"beginbfrange")) == 0 {
                while self.PSTokenizer_getToken(pst, tok1, 256, n1) != 0 {
                    if self.external.c.memory.strcmp(tok1, c!(b"endbfrange")) == 0 {
                        break;
                    }
                    if self.PSTokenizer_getToken(pst, tok2, 256, n2) == 0 || self.external.c.memory.strcmp(tok2, c!(b"endbfrange")) == 0 || self.PSTokenizer_getToken(pst, tok3, 256, n3) == 0 || self.external.c.memory.strcmp(tok3, c!(b"endbfrange")) == 0 {
                        self.c_error(0, -1, c!(b"Illegal entry in bfrange block in ToUnicode CMap"), &[]);
                        break;
                    }
                    if !(self.external.c.memory.get(tok1) as i32 == b'<' as i32 && self.external.c.memory.get(tok1.at(self.external.c.memory.get(n1) - 1)) as i32 == b'>' as i32 && self.external.c.memory.get(tok2) as i32 == b'<' as i32 && self.external.c.memory.get(tok2.at(self.external.c.memory.get(n2) - 1)) as i32 == b'>' as i32) {
                        self.c_error(0, -1, c!(b"Illegal entry in bfrange block in ToUnicode CMap"), &[]);
                        continue;
                    }
                    self.external.c.memory.set(tok2.at(self.external.c.memory.get(n2) - 1), b'\0' as i8);
                    self.external.c.memory.set(tok1.at(self.external.c.memory.get(n1) - 1), b'\0' as i8);
                    if self.parseHex(tok1.at(1), self.external.c.memory.get(n1) - 2, code1) == 0 || self.parseHex(tok2.at(1), self.external.c.memory.get(n2) - 2, code2) == 0 {
                        self.c_error(0, -1, c!(b"Illegal entry in bfrange block in ToUnicode CMap"), &[]);
                        continue;
                    }
                    if self.external.c.memory.get(code1) > maxCode || self.external.c.memory.get(code2) > maxCode {
                        self.c_error(0, -1, c!(b"Invalid entry in bfrange block in ToUnicode CMap"), &[]);
                        if self.external.c.memory.get(code2) > maxCode {
                            self.external.c.memory.set(code2, maxCode);
                        }
                    }
                    if self.external.c.memory.strcmp(tok3, c!(b"[")) == 0 {
                        i = 0;
                        while self.PSTokenizer_getToken(pst, tok1, 256, n1) != 0 {
                            if self.external.c.memory.strcmp(tok1, c!(b"]")) == 0 {
                                break;
                            }
                            if self.external.c.memory.get(tok1) as i32 == b'<' as i32 && self.external.c.memory.get(tok1.at(self.external.c.memory.get(n1) - 1)) as i32 == b'>' as i32 {
                                if self.external.c.memory.get(code1).wrapping_add(i) <= self.external.c.memory.get(code2) {
                                    self.external.c.memory.set(tok1.at(self.external.c.memory.get(n1) - 1), b'\0' as i8);
                                    self.CharCodeToUnicode_addMapping(this, self.external.c.memory.get(code1).wrapping_add(i), tok1.at(1), self.external.c.memory.get(n1) - 2, 0);
                                    ok = 1;
                                }
                            } else {
                                self.c_error(0, -1, c!(b"Illegal entry in bfrange block in ToUnicode CMap"), &[]);
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if self.external.c.memory.get(tok3) as i32 == b'<' as i32 && self.external.c.memory.get(tok3.at(self.external.c.memory.get(n3) - 1)) as i32 == b'>' as i32 {
                        self.external.c.memory.set(tok3.at(self.external.c.memory.get(n3) - 1), b'\0' as i8);
                        i = 0;
                        while self.external.c.memory.get(code1) <= self.external.c.memory.get(code2) {
                            self.CharCodeToUnicode_addMapping(this, self.external.c.memory.get(code1), tok3.at(1), self.external.c.memory.get(n3) - 2, i as i32);
                            ok = 1;
                            self.external.c.memory.set(code1, self.external.c.memory.get(code1).wrapping_add(1));
                            i = i.wrapping_add(1);
                        }
                    } else {
                        self.c_error(0, -1, c!(b"Illegal entry in bfrange block in ToUnicode CMap"), &[]);
                    }
                }
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else if self.external.c.memory.strcmp(tok2, c!(b"begincidchar")) == 0 {
                self.c_error(0, -1, c!(b"Invalid 'begincidchar' operator in ToUnicode CMap"), &[]);
                while self.PSTokenizer_getToken(pst, tok1, 256, n1) != 0 {
                    if self.external.c.memory.strcmp(tok1, c!(b"endcidchar")) == 0 {
                        break;
                    }
                    if self.PSTokenizer_getToken(pst, tok2, 256, n2) == 0 || self.external.c.memory.strcmp(tok2, c!(b"endcidchar")) == 0 {
                        self.c_error(0, -1, c!(b"Illegal entry in cidchar block in ToUnicode CMap"), &[]);
                        break;
                    }
                    if !(self.external.c.memory.get(tok1) as i32 == b'<' as i32 && self.external.c.memory.get(tok1.at(self.external.c.memory.get(n1) - 1)) as i32 == b'>' as i32) {
                        self.c_error(0, -1, c!(b"Illegal entry in cidchar block in ToUnicode CMap"), &[]);
                        continue;
                    }
                    self.external.c.memory.set(tok1.at(self.external.c.memory.get(n1) - 1), b'\0' as i8);
                    if self.parseHex(tok1.at(1), self.external.c.memory.get(n1) - 2, code1) == 0 {
                        self.c_error(0, -1, c!(b"Illegal entry in cidchar block in ToUnicode CMap"), &[]);
                        continue;
                    }
                    if self.external.c.memory.get(code1) > maxCode {
                        self.c_error(0, -1, c!(b"Invalid entry in cidchar block in ToUnicode CMap"), &[]);
                    }
                    let value = self.external.c.memory.atoi(tok2) as u32;
                    self.CharCodeToUnicode_addMappingInt(this, self.external.c.memory.get(code1), value);
                    ok = 1;
                }
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else if self.external.c.memory.strcmp(tok2, c!(b"begincidrange")) == 0 {
                self.c_error(0, -1, c!(b"Invalid 'begincidrange' operator in ToUnicode CMap"), &[]);
                while self.PSTokenizer_getToken(pst, tok1, 256, n1) != 0 {
                    if self.external.c.memory.strcmp(tok1, c!(b"endcidrange")) == 0 {
                        break;
                    }
                    if self.PSTokenizer_getToken(pst, tok2, 256, n2) == 0 || self.external.c.memory.strcmp(tok2, c!(b"endcidrange")) == 0 || self.PSTokenizer_getToken(pst, tok3, 256, n3) == 0 || self.external.c.memory.strcmp(tok3, c!(b"endcidrange")) == 0 {
                        self.c_error(0, -1, c!(b"Illegal entry in cidrange block in ToUnicode CMap"), &[]);
                        break;
                    }
                    if !(self.external.c.memory.get(tok1) as i32 == b'<' as i32 && self.external.c.memory.get(tok1.at(self.external.c.memory.get(n1) - 1)) as i32 == b'>' as i32 && self.external.c.memory.get(tok2) as i32 == b'<' as i32 && self.external.c.memory.get(tok2.at(self.external.c.memory.get(n2) - 1)) as i32 == b'>' as i32) {
                        self.c_error(0, -1, c!(b"Illegal entry in cidrange block in ToUnicode CMap"), &[]);
                        continue;
                    }
                    self.external.c.memory.set(tok2.at(self.external.c.memory.get(n2) - 1), b'\0' as i8);
                    self.external.c.memory.set(tok1.at(self.external.c.memory.get(n1) - 1), b'\0' as i8);
                    if self.parseHex(tok1.at(1), self.external.c.memory.get(n1) - 2, code1) == 0 || self.parseHex(tok2.at(1), self.external.c.memory.get(n2) - 2, code2) == 0 {
                        self.c_error(0, -1, c!(b"Illegal entry in cidrange block in ToUnicode CMap"), &[]);
                        continue;
                    }
                    if self.external.c.memory.get(code1) > maxCode || self.external.c.memory.get(code2) > maxCode {
                        self.c_error(0, -1, c!(b"Invalid entry in cidrange block in ToUnicode CMap"), &[]);
                        if self.external.c.memory.get(code2) > maxCode {
                            self.external.c.memory.set(code2, maxCode);
                        }
                    }
                    i = self.external.c.memory.atoi(tok3) as u32;
                    while self.external.c.memory.get(code1) <= self.external.c.memory.get(code2) {
                        self.CharCodeToUnicode_addMappingInt(this, self.external.c.memory.get(code1), i);
                        ok = 1;
                        self.external.c.memory.set(code1, self.external.c.memory.get(code1).wrapping_add(1));
                        i = i.wrapping_add(1);
                    }
                }
                self.PSTokenizer_getToken(pst, tok1, 256, n1);
            } else {
                self.external.c.memory.strcpy(tok1, tok2);
            }
        }
        self.PSTokenizer_delete(pst);
        let result = ok;
        self.external.c.memory.leave(frame);
        result
    }

    fn CharCodeToUnicode_new_2(&mut self, tagA: Ptr<GString>) -> Ptr<CharCodeToUnicode> {
        let made: Ptr<CharCodeToUnicode> = self.external.c.memory.malloc(48).cast::<CharCodeToUnicode>();
        self.CharCodeToUnicode_init_2(made, tagA);
        made
    }

    fn CharCodeToUnicode_match(&mut self, this: Ptr<CharCodeToUnicode>, tagA: Ptr<GString>) -> i32 {
        i32::from(!self.external.c.memory.get(this.tag()).is_null() && self.GString_cmp(self.external.c.memory.get(this.tag()), tagA) == 0)
    }

    fn CharCodeToUnicode_incRefCnt(&mut self, this: Ptr<CharCodeToUnicode>) {
        self.external.c.memory.set(this.refCnt(), self.external.c.memory.get(this.refCnt()) + 1);
    }

    fn parseHex(&mut self, s: Ptr<i8>, len: i32, val: Ptr<u32>) -> i32 {
        let mut i: i32 = 0;
        let mut x: i32 = 0;
        self.external.c.memory.set(val, 0);
        i = 0;
        while i < len {
            x = self.external.c.memory.get(self.external.c.hexCharVals.at(self.external.c.memory.get(s.at(i)) as i32 & 255));
            if x < 0 {
                return 0;
            }
            self.external.c.memory.set(val, (self.external.c.memory.get(val) << 4).wrapping_add(x as u32));
            i += 1;
        }
        1
    }

    fn CharCodeToUnicode_init(&mut self, this: Ptr<CharCodeToUnicode>) {
        self.external.c.memory.set(this.tag(), Ptr::null());
        self.external.c.memory.set(this.map(), Ptr::null());
        self.external.c.memory.set(this.mapLen(), 0);
        self.external.c.memory.set(this.sMap(), Ptr::null());
        self.external.c.memory.set(this.sMapSize(), 0);
        self.external.c.memory.set(this.sMapLen(), 0);
        self.external.c.memory.set(this.refCnt(), 1);
    }

    pub(crate) fn CharCodeToUnicode_getCharFromFile(&mut self, data: Ptr<Void>) -> i32 {
        self.external.c.memory.fgetc(data.cast::<IoFile>())
    }

    fn CharCodeToUnicode_addMapping(&mut self, this: Ptr<CharCodeToUnicode>, code: u32, uStr: Ptr<i8>, n: i32, offset: i32) {
        let frame = self.external.c.memory.enter();
        let u = self.external.c.memory.local::<u32>(8);
        let mut oldLen: u32 = 0;
        let mut i: u32 = 0;
        let mut uLen: i32 = 0;
        let mut j: i32 = 0;
        if code > 16777215 {
            self.external.c.memory.leave(frame);
            return;
        }
        uLen = self.CharCodeToUnicode_parseUTF16String(this, uStr, n, u);
        if uLen == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        if code >= self.external.c.memory.get(this.mapLen()) {
            oldLen = self.external.c.memory.get(this.mapLen());
            self.external.c.memory.set(this.mapLen(), if self.external.c.memory.get(this.mapLen()) != 0 { 2_u32.wrapping_mul(self.external.c.memory.get(this.mapLen())) } else { 256 });
            if code >= self.external.c.memory.get(this.mapLen()) {
                self.external.c.memory.set(this.mapLen(), code.wrapping_add(256) & 4294967040);
            }
            let value = self.greallocn(self.external.c.memory.get(this.map()).cast::<Void>(), self.external.c.memory.get(this.mapLen()) as i32, 4).cast::<u32>();
            self.external.c.memory.set(this.map(), value);
            i = oldLen;
            while i < self.external.c.memory.get(this.mapLen()) {
                self.external.c.memory.set(self.external.c.memory.get(this.map()).at(i), 0);
                i = i.wrapping_add(1);
            }
        }
        if uLen == 1 {
            self.external.c.memory.set(self.external.c.memory.get(this.map()).at(code), self.external.c.memory.get(u).wrapping_add(offset as u32));
        } else {
            if self.external.c.memory.get(this.sMapLen()) >= self.external.c.memory.get(this.sMapSize()) {
                self.external.c.memory.set(this.sMapSize(), self.external.c.memory.get(this.sMapSize()) + 16);
                let value_2 = self.greallocn(self.external.c.memory.get(this.sMap()).cast::<Void>(), self.external.c.memory.get(this.sMapSize()), 40).cast::<CharCodeToUnicodeString>();
                self.external.c.memory.set(this.sMap(), value_2);
            }
            self.external.c.memory.set(self.external.c.memory.get(this.map()).at(code), 0);
            self.external.c.memory.set(self.external.c.memory.get(this.sMap()).at(self.external.c.memory.get(this.sMapLen())).c(), code);
            j = 0;
            while j < uLen {
                self.external.c.memory.set(self.external.c.memory.get(this.sMap()).at(self.external.c.memory.get(this.sMapLen())).u().at(j), self.external.c.memory.get(u.at(j)));
                j += 1;
            }
            let place = self.external.c.memory.get(this.sMap()).at(self.external.c.memory.get(this.sMapLen())).u().at(uLen - 1);
            self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(offset as u32));
            self.external.c.memory.set(self.external.c.memory.get(this.sMap()).at(self.external.c.memory.get(this.sMapLen())).len(), uLen);
            self.external.c.memory.set(this.sMapLen(), self.external.c.memory.get(this.sMapLen()) + 1);
        }
        self.external.c.memory.leave(frame);
    }

    fn CharCodeToUnicode_addMappingInt(&mut self, this: Ptr<CharCodeToUnicode>, code: u32, u: u32) {
        let mut oldLen: u32 = 0;
        let mut i: u32 = 0;
        if code > 16777215 {
            return;
        }
        if code >= self.external.c.memory.get(this.mapLen()) {
            oldLen = self.external.c.memory.get(this.mapLen());
            self.external.c.memory.set(this.mapLen(), if self.external.c.memory.get(this.mapLen()) != 0 { 2_u32.wrapping_mul(self.external.c.memory.get(this.mapLen())) } else { 256 });
            if code >= self.external.c.memory.get(this.mapLen()) {
                self.external.c.memory.set(this.mapLen(), code.wrapping_add(256) & 4294967040);
            }
            let value = self.greallocn(self.external.c.memory.get(this.map()).cast::<Void>(), self.external.c.memory.get(this.mapLen()) as i32, 4).cast::<u32>();
            self.external.c.memory.set(this.map(), value);
            i = oldLen;
            while i < self.external.c.memory.get(this.mapLen()) {
                self.external.c.memory.set(self.external.c.memory.get(this.map()).at(i), 0);
                i = i.wrapping_add(1);
            }
        }
        self.external.c.memory.set(self.external.c.memory.get(this.map()).at(code), u);
    }

    fn CharCodeToUnicode_init_2(&mut self, this: Ptr<CharCodeToUnicode>, tagA: Ptr<GString>) {
        let mut i: u32 = 0;
        self.external.c.memory.set(this.tag(), tagA);
        self.external.c.memory.set(this.mapLen(), 256);
        let value = self.gmallocn(self.external.c.memory.get(this.mapLen()) as i32, 4).cast::<u32>();
        self.external.c.memory.set(this.map(), value);
        i = 0;
        while i < self.external.c.memory.get(this.mapLen()) {
            self.external.c.memory.set(self.external.c.memory.get(this.map()).at(i), 0);
            i = i.wrapping_add(1);
        }
        self.external.c.memory.set(this.sMap(), Ptr::null());
        self.external.c.memory.set(this.sMapSize(), 0);
        self.external.c.memory.set(this.sMapLen(), 0);
        self.external.c.memory.set(this.refCnt(), 1);
    }

    fn CharCodeToUnicode_parseUTF16String(&mut self, this: Ptr<CharCodeToUnicode>, uStr: Ptr<i8>, n: i32, uOut: Ptr<u32>) -> i32 {
        let frame = self.external.c.memory.enter();
        let u = self.external.c.memory.local::<u32>(1);
        let mut i: i32 = 0;
        let mut uLen: i32 = 0;
        while i < n {
            let mut j: i32 = n;
            if j - i > 4 {
                j = i + 4;
            }
            if self.parseHex(uStr.at(i), j - i, u) == 0 {
                self.c_error(0, -1, c!(b"Illegal entry in ToUnicode CMap"), &[]);
                self.external.c.memory.leave(frame);
                return 0;
            }
            if uLen > 0 && self.external.c.memory.get(uOut.at(uLen - 1)) >= 55296 && self.external.c.memory.get(uOut.at(uLen - 1)) <= 56319 && self.external.c.memory.get(u) >= 56320 && self.external.c.memory.get(u) <= 57343 {
                self.external.c.memory.set(uOut.at(uLen - 1), 65536_u32.wrapping_add((self.external.c.memory.get(uOut.at(uLen - 1)) & 1023) << 10).wrapping_add(self.external.c.memory.get(u) & 1023));
            } else if uLen < 8 {
                let old = uLen;
                uLen += 1;
                self.external.c.memory.set(uOut.at(old), self.external.c.memory.get(u));
            }
            i = j;
        }
        let result = uLen;
        self.external.c.memory.leave(frame);
        result
    }
}
