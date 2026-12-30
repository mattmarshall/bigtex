//! From `FoFiIdentifier`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn GList_getLength(&mut self, this: Ptr<GList>) -> i32 {
        self.external.c.memory.get(this.length())
    }

    pub(crate) fn GList_get(&mut self, this: Ptr<GList>, i: i32) -> Ptr<Void> {
        self.external.c.memory.get(self.external.c.memory.get(this.data()).at(i))
    }

    pub(crate) fn GList_delete(&mut self, object: Ptr<GList>) {
        if !object.is_null() {
            self.GList_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn FoFiIdentifier_identifyStream(&mut self, getChar: Function, data: Ptr<Void>) -> u32 {
        let mut reader: Ptr<StreamReader> = Ptr::null();
        let mut type_: u32 = 0;
        reader = self.StreamReader_make(getChar, data);
        if reader.is_null() {
            return 10;
        }
        type_ = self.identify(reader.cast::<Reader>());
        self.StreamReader_delete(reader);
        type_
    }

    fn StreamReader_make(&mut self, getCharA: Function, dataA: Ptr<Void>) -> Ptr<StreamReader> {
        self.StreamReader_new(getCharA, dataA)
    }

    fn identify(&mut self, reader: Ptr<Reader>) -> u32 {
        let frame = self.external.c.memory.enter();
        let n = self.external.c.memory.local::<u32>(1);
        if self.Reader_cmp_virtual(reader, 0, c!(b"%!PS-AdobeFont-1")) != 0 || self.Reader_cmp_virtual(reader, 0, c!(b"%!FontType1")) != 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        if self.Reader_getByte_virtual(reader, 0) == 128 && self.Reader_getByte_virtual(reader, 1) == 1 && self.Reader_getU32LE_virtual(reader, 2, n) != 0 {
            if self.external.c.memory.get(n) >= 16 && self.Reader_cmp_virtual(reader, 6, c!(b"%!PS-AdobeFont-1")) != 0 || self.external.c.memory.get(n) >= 11 && self.Reader_cmp_virtual(reader, 6, c!(b"%!FontType1")) != 0 {
                self.external.c.memory.leave(frame);
                return 1;
            }
        }
        if self.Reader_getByte_virtual(reader, 0) == 0 && self.Reader_getByte_virtual(reader, 1) == 1 && self.Reader_getByte_virtual(reader, 2) == 0 && self.Reader_getByte_virtual(reader, 3) == 0 || self.Reader_getByte_virtual(reader, 0) == 116 && self.Reader_getByte_virtual(reader, 1) == 114 && self.Reader_getByte_virtual(reader, 2) == 117 && self.Reader_getByte_virtual(reader, 3) == 101 {
            self.external.c.memory.leave(frame);
            return 4;
        }
        if self.Reader_getByte_virtual(reader, 0) == 116 && self.Reader_getByte_virtual(reader, 1) == 116 && self.Reader_getByte_virtual(reader, 2) == 99 && self.Reader_getByte_virtual(reader, 3) == 102 {
            self.external.c.memory.leave(frame);
            return 5;
        }
        if self.Reader_getByte_virtual(reader, 0) == 79 && self.Reader_getByte_virtual(reader, 1) == 84 && self.Reader_getByte_virtual(reader, 2) == 84 && self.Reader_getByte_virtual(reader, 3) == 79 {
            let result = self.identifyOpenType(reader);
            self.external.c.memory.leave(frame);
            return result;
        }
        if self.Reader_getByte_virtual(reader, 0) == 1 && self.Reader_getByte_virtual(reader, 1) == 0 {
            let result_2 = self.identifyCFF(reader, 0);
            self.external.c.memory.leave(frame);
            return result_2;
        }
        if self.Reader_getByte_virtual(reader, 1) == 1 && self.Reader_getByte_virtual(reader, 2) == 0 {
            let result_3 = self.identifyCFF(reader, 1);
            self.external.c.memory.leave(frame);
            return result_3;
        }
        self.external.c.memory.leave(frame);
        9
    }

    fn StreamReader_delete(&mut self, object: Ptr<StreamReader>) {
        if !object.is_null() {
            self.Reader_drop_virtual(object.cast::<Reader>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn StreamReader_new(&mut self, getCharA: Function, dataA: Ptr<Void>) -> Ptr<StreamReader> {
        let made: Ptr<StreamReader> = self.external.c.memory.malloc(1064).cast::<StreamReader>();
        self.StreamReader_init(made, getCharA, dataA);
        made
    }

    fn StreamReader_cmp(&mut self, this: Ptr<StreamReader>, pos: i32, s: Ptr<i8>) -> i32 {
        let mut n: i32 = 0;
        n = self.external.c.memory.strlen(s) as i32;
        if self.StreamReader_fillBuf(this, pos, n) == 0 {
            return 0;
        }
        i32::from(self.external.c.memory.memcmp(this.buf().at(-self.external.c.memory.get(this.bufPos())).at(pos).cast::<Void>(), s.cast::<Void>(), n as u64) == 0)
    }

    fn StreamReader_getByte(&mut self, this: Ptr<StreamReader>, pos: i32) -> i32 {
        if self.StreamReader_fillBuf(this, pos, 1) == 0 {
            return -1;
        }
        self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()))) as i32 & 255
    }

    fn StreamReader_getU32LE(&mut self, this: Ptr<StreamReader>, pos: i32, val: Ptr<u32>) -> i32 {
        if self.StreamReader_fillBuf(this, pos, 4) == 0 {
            return 0;
        }
        self.external.c.memory.set(val, ((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()))) as i32 & 255) + ((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()) + 1)) as i32 & 255) << 8) + ((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()) + 2)) as i32 & 255) << 16) + ((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()) + 3)) as i32 & 255) << 24)) as u32);
        1
    }

    fn identifyOpenType(&mut self, reader: Ptr<Reader>) -> u32 {
        let frame = self.external.c.memory.enter();
        let offset = self.external.c.memory.local::<u32>(1);
        let nTables = self.external.c.memory.local::<i32>(1);
        let mut type_: u32 = 0;
        let mut i: i32 = 0;
        if self.Reader_getU16BE_virtual(reader, 4, nTables) == 0 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        i = 0;
        while i < self.external.c.memory.get(nTables) {
            if self.Reader_cmp_virtual(reader, 12 + i * 16, c!(b"CFF ")) != 0 {
                if self.Reader_getU32BE_virtual(reader, 12 + i * 16 + 8, offset) != 0 && self.external.c.memory.get(offset) < 2147483647 {
                    type_ = self.identifyCFF(reader, self.external.c.memory.get(offset) as i32);
                    if type_ as i32 == 2 {
                        type_ = 6;
                    } else if type_ as i32 == 3 {
                        type_ = 7;
                    }
                    let result = type_;
                    self.external.c.memory.leave(frame);
                    return result;
                }
                self.external.c.memory.leave(frame);
                return 9;
            }
            i += 1;
        }
        self.external.c.memory.leave(frame);
        9
    }

    fn identifyCFF(&mut self, reader: Ptr<Reader>, start: i32) -> u32 {
        let frame = self.external.c.memory.enter();
        let offset0 = self.external.c.memory.local::<u32>(1);
        let offset1 = self.external.c.memory.local::<u32>(1);
        let n = self.external.c.memory.local::<i32>(1);
        let mut hdrSize: i32 = 0;
        let mut offSize0: i32 = 0;
        let mut offSize1: i32 = 0;
        let mut pos: i32 = 0;
        let mut endPos: i32 = 0;
        let mut b0: i32 = 0;
        if self.Reader_getByte_virtual(reader, start) != 1 || self.Reader_getByte_virtual(reader, start + 1) != 0 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        hdrSize = self.Reader_getByte_virtual(reader, start + 2);
        if hdrSize < 0 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        offSize0 = self.Reader_getByte_virtual(reader, start + 3);
        if offSize0 < 1 || offSize0 > 4 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        pos = start + hdrSize;
        if pos < 0 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        if self.Reader_getU16BE_virtual(reader, pos, n) == 0 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        if self.external.c.memory.get(n) == 0 {
            pos += 2;
        } else {
            offSize1 = self.Reader_getByte_virtual(reader, pos + 2);
            if offSize1 < 1 || offSize1 > 4 {
                self.external.c.memory.leave(frame);
                return 9;
            }
            if self.Reader_getUVarBE_virtual(reader, pos + 3 + self.external.c.memory.get(n) * offSize1, offSize1, offset1) == 0 || self.external.c.memory.get(offset1) > 2147483647 {
                self.external.c.memory.leave(frame);
                return 9;
            }
            pos += 3 + (self.external.c.memory.get(n) + 1) * offSize1 + self.external.c.memory.get(offset1) as i32 - 1;
        }
        if pos < 0 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        if self.Reader_getU16BE_virtual(reader, pos, n) == 0 || self.external.c.memory.get(n) < 1 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        offSize1 = self.Reader_getByte_virtual(reader, pos + 2);
        if offSize1 < 1 || offSize1 > 4 {
            self.external.c.memory.leave(frame);
            return 9;
        }
        if self.Reader_getUVarBE_virtual(reader, pos + 3, offSize1, offset0) == 0 || self.external.c.memory.get(offset0) > 2147483647 || self.Reader_getUVarBE_virtual(reader, pos + 3 + offSize1, offSize1, offset1) == 0 || self.external.c.memory.get(offset1) > 2147483647 || self.external.c.memory.get(offset0) > self.external.c.memory.get(offset1) {
            self.external.c.memory.leave(frame);
            return 9;
        }
        pos = pos + 3 + (self.external.c.memory.get(n) + 1) * offSize1 + self.external.c.memory.get(offset0) as i32 - 1;
        endPos = pos + 3 + (self.external.c.memory.get(n) + 1) * offSize1 + self.external.c.memory.get(offset1) as i32 - 1;
        if pos < 0 || endPos < 0 || pos > endPos {
            self.external.c.memory.leave(frame);
            return 9;
        }
        while pos >= 0 && pos < endPos {
            b0 = self.Reader_getByte_virtual(reader, pos);
            if b0 == 28 {
                pos += 3;
            } else if b0 == 29 {
                pos += 5;
            } else if b0 >= 247 && b0 <= 254 {
                pos += 2;
            } else if b0 >= 32 && b0 <= 246 {
                pos += 1;
            } else {
                break;
            }
        }
        if pos + 1 < endPos && self.Reader_getByte_virtual(reader, pos) == 12 && self.Reader_getByte_virtual(reader, pos + 1) == 30 {
            self.external.c.memory.leave(frame);
            return 3;
        } else {
            self.external.c.memory.leave(frame);
            return 2;
        }
    }

    fn StreamReader_drop(&mut self, this: Ptr<StreamReader>) {
        self.external.c.memory.set(this.cast::<Reader>().class(), 43);
        self.Reader_drop(this.cast::<Reader>());
    }

    fn StreamReader_init(&mut self, this: Ptr<StreamReader>, getCharA: Function, dataA: Ptr<Void>) {
        self.Reader_init_2(this.cast::<Reader>());
        self.external.c.memory.set(this.cast::<Reader>().class(), 43);
        self.external.c.memory.set(this.getChar(), getCharA);
        self.external.c.memory.set(this.data(), dataA);
        self.external.c.memory.set(this.streamPos(), 0);
        self.external.c.memory.set(this.bufPos(), 0);
        self.external.c.memory.set(this.bufLen(), 0);
    }

    fn StreamReader_fillBuf(&mut self, this: Ptr<StreamReader>, pos: i32, len: i32) -> i32 {
        let mut c: i32 = 0;
        if pos < 0 || len < 0 || len > 1024 || pos > 2147482623 {
            return 0;
        }
        if pos < self.external.c.memory.get(this.bufPos()) {
            return 0;
        }
        if pos + len > self.external.c.memory.get(this.bufPos()) + 1024 {
            if pos < self.external.c.memory.get(this.bufPos()) + self.external.c.memory.get(this.bufLen()) {
                self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()) - (pos - self.external.c.memory.get(this.bufPos())));
                self.external.c.memory.memmove(this.buf().cast::<Void>(), this.buf().at(pos - self.external.c.memory.get(this.bufPos())).cast::<Void>(), self.external.c.memory.get(this.bufLen()) as u64);
                self.external.c.memory.set(this.bufPos(), pos);
            } else {
                self.external.c.memory.set(this.bufPos(), self.external.c.memory.get(this.bufPos()) + self.external.c.memory.get(this.bufLen()));
                self.external.c.memory.set(this.bufLen(), 0);
                while self.external.c.memory.get(this.bufPos()) < pos {
                    c = self.call_1(self.external.c.memory.get(this.getChar()), self.external.c.memory.get(this.data()));
                    if c < 0 {
                        return 0;
                    }
                    self.external.c.memory.set(this.bufPos(), self.external.c.memory.get(this.bufPos()) + 1);
                }
            }
        }
        while self.external.c.memory.get(this.bufPos()) + self.external.c.memory.get(this.bufLen()) < pos + len {
            c = self.call_1(self.external.c.memory.get(this.getChar()), self.external.c.memory.get(this.data()));
            if c < 0 {
                return 0;
            }
            let old = self.external.c.memory.get(this.bufLen());
            self.external.c.memory.set(this.bufLen(), old + 1);
            self.external.c.memory.set(this.buf().at(old), c as i8);
        }
        1
    }

    fn StreamReader_getU16BE(&mut self, this: Ptr<StreamReader>, pos: i32, val: Ptr<i32>) -> i32 {
        if self.StreamReader_fillBuf(this, pos, 2) == 0 {
            return 0;
        }
        self.external.c.memory.set(val, ((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()))) as i32 & 255) << 8) + (self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()) + 1)) as i32 & 255));
        1
    }

    fn StreamReader_getU32BE(&mut self, this: Ptr<StreamReader>, pos: i32, val: Ptr<u32>) -> i32 {
        if self.StreamReader_fillBuf(this, pos, 4) == 0 {
            return 0;
        }
        self.external.c.memory.set(val, (((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()))) as i32 & 255) << 24) + ((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()) + 1)) as i32 & 255) << 16) + ((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()) + 2)) as i32 & 255) << 8) + (self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()) + 3)) as i32 & 255)) as u32);
        1
    }

    fn StreamReader_getUVarBE(&mut self, this: Ptr<StreamReader>, pos: i32, size: i32, val: Ptr<u32>) -> i32 {
        let mut i: i32 = 0;
        if size < 1 || size > 4 || self.StreamReader_fillBuf(this, pos, size) == 0 {
            return 0;
        }
        self.external.c.memory.set(val, 0);
        i = 0;
        while i < size {
            self.external.c.memory.set(val, (self.external.c.memory.get(val) << 8).wrapping_add((self.external.c.memory.get(this.buf().at(pos - self.external.c.memory.get(this.bufPos()) + i)) as i32 & 255) as u32));
            i += 1;
        }
        1
    }

    fn Reader_drop(&mut self, this: Ptr<Reader>) {
        self.external.c.memory.set(this.class(), 40);
    }

    fn Reader_init_2(&mut self, this: Ptr<Reader>) {
        self.external.c.memory.set(this.class(), 40);
    }

    fn Reader_cmp_virtual(&mut self, this: Ptr<Reader>, a1: i32, a2: Ptr<i8>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            43 => {
                return self.StreamReader_cmp(this.cast::<StreamReader>(), a1, a2);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn Reader_getByte_virtual(&mut self, this: Ptr<Reader>, a1: i32) -> i32 {
        match self.external.c.memory.get(this.class()) {
            43 => {
                return self.StreamReader_getByte(this.cast::<StreamReader>(), a1);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn Reader_getU32LE_virtual(&mut self, this: Ptr<Reader>, a1: i32, a2: Ptr<u32>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            43 => {
                return self.StreamReader_getU32LE(this.cast::<StreamReader>(), a1, a2);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn Reader_drop_virtual(&mut self, this: Ptr<Reader>) {
        match self.external.c.memory.get(this.class()) {
            43 => {
                self.StreamReader_drop(this.cast::<StreamReader>());
            }
            40 => {
                self.Reader_drop(this);
            }
            _ => {}
        }
    }

    fn Reader_getU16BE_virtual(&mut self, this: Ptr<Reader>, a1: i32, a2: Ptr<i32>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            43 => {
                return self.StreamReader_getU16BE(this.cast::<StreamReader>(), a1, a2);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn Reader_getU32BE_virtual(&mut self, this: Ptr<Reader>, a1: i32, a2: Ptr<u32>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            43 => {
                return self.StreamReader_getU32BE(this.cast::<StreamReader>(), a1, a2);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }

    fn Reader_getUVarBE_virtual(&mut self, this: Ptr<Reader>, a1: i32, a2: i32, a3: Ptr<u32>) -> i32 {
        match self.external.c.memory.get(this.class()) {
            43 => {
                return self.StreamReader_getUVarBE(this.cast::<StreamReader>(), a1, a2, a3);
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }
}
