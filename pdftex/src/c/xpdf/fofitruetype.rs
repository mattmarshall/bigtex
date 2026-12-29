//! From `FoFiTrueType`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn GHash_delete(&mut self, object: Ptr<GHash>) {
        if !object.is_null() {
            self.GHash_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn FoFiType1C_delete(&mut self, object: Ptr<FoFiType1C>) {
        if !object.is_null() {
            self.FoFiBase_drop_virtual(object.cast::<FoFiBase>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn FoFiTrueType_make(&mut self, fileA: Ptr<i8>, lenA: i32, fontNum: i32, allowHeadlessCFF: i32) -> Ptr<FoFiTrueType> {
        let mut ff: Ptr<FoFiTrueType> = Ptr::null();
        ff = self.FoFiTrueType_new(fileA, lenA, 0, fontNum, 0, allowHeadlessCFF);
        if self.external.c.memory.get(ff.parsedOk()) == 0 {
            self.FoFiTrueType_delete(ff);
            return Ptr::null();
        }
        ff
    }

    pub(crate) fn FoFiTrueType_getNumCmaps(&mut self, this: Ptr<FoFiTrueType>) -> i32 {
        self.external.c.memory.get(this.nCmaps())
    }

    pub(crate) fn FoFiTrueType_getCmapPlatform(&mut self, this: Ptr<FoFiTrueType>, i: i32) -> i32 {
        self.external.c.memory.get(self.external.c.memory.get(this.cmaps()).at(i).platform())
    }

    pub(crate) fn FoFiTrueType_getCmapEncoding(&mut self, this: Ptr<FoFiTrueType>, i: i32) -> i32 {
        self.external.c.memory.get(self.external.c.memory.get(this.cmaps()).at(i).encoding())
    }

    pub(crate) fn FoFiTrueType_getNumGlyphs(&mut self, this: Ptr<FoFiTrueType>) -> i32 {
        self.external.c.memory.get(this.nGlyphs())
    }

    pub(crate) fn FoFiTrueType_mapCodeToGID(&mut self, this: Ptr<FoFiTrueType>, i: i32, c: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let ok = self.external.c.memory.local::<i32>(1);
        let mut gid: i32 = 0;
        let mut segCnt: i32 = 0;
        let mut segEnd: i32 = 0;
        let mut segStart: i32 = 0;
        let mut segDelta: i32 = 0;
        let mut segOffset: i32 = 0;
        let mut cmapFirst: i32 = 0;
        let mut cmapLen: i32 = 0;
        let mut pos: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut m: i32 = 0;
        if i < 0 || i >= self.external.c.memory.get(this.nCmaps()) {
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.external.c.memory.set(ok, 1);
        pos = self.external.c.memory.get(self.external.c.memory.get(this.cmaps()).at(i).offset());
        match self.external.c.memory.get(self.external.c.memory.get(this.cmaps()).at(i).fmt()) {
            0 => {
                if c < 0 || c >= self.external.c.memory.get(self.external.c.memory.get(this.cmaps()).at(i).len()) - 6 {
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                gid = self.FoFiBase_getU8(this.cast::<FoFiBase>(), pos + 6 + c, ok);
            }
            2 => {
                if c < 0 || c > 255 {
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                if self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 6, ok) != 0 || self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 518 + 0, ok) != 0 || self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 518 + 2, ok) != 256 || self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 518 + 4, ok) != 0 {
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                pos = pos + 518 + 6 + self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 518 + 6, ok);
                gid = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 2 * c, ok);
            }
            4 => {
                segCnt = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 6, ok) / 2;
                a = -1;
                b = segCnt - 1;
                segEnd = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 14 + 2 * b, ok);
                if c > segEnd {
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                while b - a > 1 && self.external.c.memory.get(ok) != 0 {
                    m = (a + b) / 2;
                    segEnd = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 14 + 2 * m, ok);
                    if segEnd < c {
                        a = m;
                    } else {
                        b = m;
                    }
                }
                segStart = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 16 + 2 * segCnt + 2 * b, ok);
                segDelta = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 16 + 4 * segCnt + 2 * b, ok);
                segOffset = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 16 + 6 * segCnt + 2 * b, ok);
                if c < segStart {
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                if segOffset == 0 {
                    gid = c + segDelta & 65535;
                } else {
                    gid = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 16 + 6 * segCnt + 2 * b + segOffset + 2 * (c - segStart), ok);
                    if gid != 0 {
                        gid = gid + segDelta & 65535;
                    }
                }
            }
            6 => {
                cmapFirst = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 6, ok);
                cmapLen = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 8, ok);
                if c < cmapFirst || c >= cmapFirst + cmapLen {
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                gid = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 10 + 2 * (c - cmapFirst), ok);
            }
            _ => {
                self.external.c.memory.leave(frame);
                return 0;
            }
        }
        if self.external.c.memory.get(ok) == 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        let result = gid;
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn FoFiTrueType_delete(&mut self, object: Ptr<FoFiTrueType>) {
        if !object.is_null() {
            self.FoFiBase_drop_virtual(object.cast::<FoFiBase>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn FoFiTrueType_drop(&mut self, this: Ptr<FoFiTrueType>) {
        self.external.c.memory.set(this.cast::<FoFiBase>().class(), 33);
        self.gfree(self.external.c.memory.get(this.tables()).cast::<Void>());
        self.gfree(self.external.c.memory.get(this.cmaps()).cast::<Void>());
        if !self.external.c.memory.get(this.nameToGID()).is_null() {
            self.GHash_delete(self.external.c.memory.get(this.nameToGID()));
        }
        self.FoFiBase_drop(this.cast::<FoFiBase>());
    }

    fn FoFiTrueType_new(&mut self, fileA: Ptr<i8>, lenA: i32, freeFileDataA: i32, fontNum: i32, isDfontA: i32, allowHeadlessCFF: i32) -> Ptr<FoFiTrueType> {
        let made: Ptr<FoFiTrueType> = self.external.c.memory.malloc(120).cast::<FoFiTrueType>();
        self.FoFiTrueType_init(made, fileA, lenA, freeFileDataA, fontNum, isDfontA, allowHeadlessCFF);
        made
    }

    fn FoFiTrueType_init(&mut self, this: Ptr<FoFiTrueType>, fileA: Ptr<i8>, lenA: i32, freeFileDataA: i32, fontNum: i32, isDfontA: i32, allowHeadlessCFF: i32) {
        self.FoFiBase_init(this.cast::<FoFiBase>(), fileA, lenA, freeFileDataA);
        self.external.c.memory.set(this.cast::<FoFiBase>().class(), 33);
        self.external.c.memory.set(this.tables(), Ptr::null());
        self.external.c.memory.set(this.nTables(), 0);
        self.external.c.memory.set(this.cmaps(), Ptr::null());
        self.external.c.memory.set(this.nCmaps(), 0);
        self.external.c.memory.set(this.nameToGID(), Ptr::null());
        self.external.c.memory.set(this.isDfont(), isDfontA);
        self.external.c.memory.set(this.isTTC(), 0);
        self.external.c.memory.set(this.parsedOk(), 0);
        self.FoFiTrueType_parse(this, fontNum, allowHeadlessCFF);
    }

    fn FoFiTrueType_parse(&mut self, this: Ptr<FoFiTrueType>, fontNum: i32, allowHeadlessCFF: i32) {
        let frame = self.external.c.memory.enter();
        let offset = self.external.c.memory.local::<i32>(1);
        let pos = self.external.c.memory.local::<i32>(1);
        let mut topTag: u32 = 0;
        let mut ver: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        self.external.c.memory.set(this.parsedOk(), 1);
        if self.external.c.memory.get(this.isDfont()) != 0 {
            self.FoFiTrueType_parseDfont(this, fontNum, offset, pos);
        } else {
            self.external.c.memory.set(offset, 0);
            topTag = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), 0, this.parsedOk());
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.external.c.memory.leave(frame);
                return;
            }
            if topTag == 1953784678 {
                self.FoFiTrueType_parseTTC(this, fontNum, pos);
            } else {
                self.external.c.memory.set(pos, 0);
            }
        }
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        ver = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), self.external.c.memory.get(offset) + self.external.c.memory.get(pos), this.parsedOk()) as i32;
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(this.openTypeCFF(), i32::from(ver == 1330926671));
        let value = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(offset) + self.external.c.memory.get(pos) + 4, this.parsedOk());
        self.external.c.memory.set(this.nTables(), value);
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        let value_2 = self.gmallocn(self.external.c.memory.get(this.nTables()), 20).cast::<TrueTypeTable>();
        self.external.c.memory.set(this.tables(), value_2);
        self.external.c.memory.set(pos, self.external.c.memory.get(pos) + 12);
        j = 0;
        i = 0;
        while i < self.external.c.memory.get(this.nTables()) {
            let value_3 = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), self.external.c.memory.get(offset) + self.external.c.memory.get(pos), this.parsedOk());
            self.external.c.memory.set(self.external.c.memory.get(this.tables()).at(j).tag(), value_3);
            let value_4 = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), self.external.c.memory.get(offset) + self.external.c.memory.get(pos) + 4, this.parsedOk());
            self.external.c.memory.set(self.external.c.memory.get(this.tables()).at(j).checksum(), value_4);
            let value_5 = self.external.c.memory.get(offset) + self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), self.external.c.memory.get(offset) + self.external.c.memory.get(pos) + 8, this.parsedOk()) as i32;
            self.external.c.memory.set(self.external.c.memory.get(this.tables()).at(j).offset(), value_5);
            let value_6 = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), self.external.c.memory.get(offset) + self.external.c.memory.get(pos) + 12, this.parsedOk()) as i32;
            self.external.c.memory.set(self.external.c.memory.get(this.tables()).at(j).len(), value_6);
            if self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(j).offset()) >= 0 && self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(j).len()) >= 0 && self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(j).offset()) + self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(j).len()) >= self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(j).offset()) && self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(j).offset()) + self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(j).len()) <= self.external.c.memory.get(this.cast::<FoFiBase>().len()) {
                j += 1;
            }
            self.external.c.memory.set(pos, self.external.c.memory.get(pos) + 16);
            i += 1;
        }
        self.external.c.memory.set(this.nTables(), j);
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        self.external.c.memory.set(this.headlessCFF(), 0);
        if self.FoFiTrueType_seekTable(this, c!(b"head")) < 0 {
            if self.external.c.memory.get(this.openTypeCFF()) != 0 && allowHeadlessCFF != 0 && self.FoFiTrueType_seekTable(this, c!(b"CFF ")) >= 0 {
                self.external.c.memory.set(this.headlessCFF(), 1);
                self.external.c.memory.set(this.nGlyphs(), 0);
                self.external.c.memory.set(this.bbox().at(3), 0);
                self.external.c.memory.set(this.bbox().at(2), 0);
                self.external.c.memory.set(this.bbox().at(1), 0);
                self.external.c.memory.set(this.bbox(), 0);
                self.external.c.memory.set(this.locaFmt(), 0);
                self.external.c.memory.leave(frame);
                return;
            }
            self.external.c.memory.set(this.parsedOk(), 0);
            self.external.c.memory.leave(frame);
            return;
        }
        if self.FoFiTrueType_seekTable(this, c!(b"hhea")) < 0 || self.FoFiTrueType_seekTable(this, c!(b"maxp")) < 0 || self.FoFiTrueType_seekTable(this, c!(b"hmtx")) < 0 || self.external.c.memory.get(this.openTypeCFF()) == 0 && self.FoFiTrueType_seekTable(this, c!(b"loca")) < 0 || self.external.c.memory.get(this.openTypeCFF()) == 0 && self.FoFiTrueType_seekTable(this, c!(b"glyf")) < 0 || self.external.c.memory.get(this.openTypeCFF()) != 0 && self.FoFiTrueType_seekTable(this, c!(b"CFF ")) < 0 {
            self.external.c.memory.set(this.parsedOk(), 0);
            self.external.c.memory.leave(frame);
            return;
        }
        i = self.FoFiTrueType_seekTable(this, c!(b"cmap"));
        if i >= 0 && self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).len()) >= 4 {
            self.external.c.memory.set(pos, self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset()) + 2);
            let value_7 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(pos), this.parsedOk());
            self.external.c.memory.set(this.nCmaps(), value_7);
            self.external.c.memory.set(pos, self.external.c.memory.get(pos) + 2);
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.external.c.memory.leave(frame);
                return;
            }
            let value_8 = self.gmallocn(self.external.c.memory.get(this.nCmaps()), 20).cast::<TrueTypeCmap>();
            self.external.c.memory.set(this.cmaps(), value_8);
            k = 0;
            j = 0;
            while j < self.external.c.memory.get(this.nCmaps()) {
                'step: {
                    let value_9 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(pos), this.parsedOk());
                    self.external.c.memory.set(self.external.c.memory.get(this.cmaps()).at(k).platform(), value_9);
                    let value_10 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(pos) + 2, this.parsedOk());
                    self.external.c.memory.set(self.external.c.memory.get(this.cmaps()).at(k).encoding(), value_10);
                    let value_11 = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), self.external.c.memory.get(pos) + 4, this.parsedOk()) as i32;
                    self.external.c.memory.set(self.external.c.memory.get(this.cmaps()).at(k).offset(), value_11);
                    self.external.c.memory.set(pos, self.external.c.memory.get(pos) + 8);
                    if self.external.c.memory.get(self.external.c.memory.get(this.cmaps()).at(k).offset()) >= self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).len()) {
                        break 'step;
                    }
                    let place = self.external.c.memory.get(this.cmaps()).at(k).offset();
                    self.external.c.memory.set(place, self.external.c.memory.get(place) + self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset()));
                    let value_12 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(self.external.c.memory.get(this.cmaps()).at(k).offset()), this.parsedOk());
                    self.external.c.memory.set(self.external.c.memory.get(this.cmaps()).at(k).fmt(), value_12);
                    let value_13 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(self.external.c.memory.get(this.cmaps()).at(k).offset()) + 2, this.parsedOk());
                    self.external.c.memory.set(self.external.c.memory.get(this.cmaps()).at(k).len(), value_13);
                    k += 1;
                }
                j += 1;
            }
            self.external.c.memory.set(this.nCmaps(), k);
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.external.c.memory.leave(frame);
                return;
            }
        }
        i = self.FoFiTrueType_seekTable(this, c!(b"maxp"));
        let value_14 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset()) + 4, this.parsedOk());
        self.external.c.memory.set(this.nGlyphs(), value_14);
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        i = self.FoFiTrueType_seekTable(this, c!(b"head"));
        let value_15 = self.FoFiBase_getS16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset()) + 36, this.parsedOk());
        self.external.c.memory.set(this.bbox(), value_15);
        let value_16 = self.FoFiBase_getS16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset()) + 38, this.parsedOk());
        self.external.c.memory.set(this.bbox().at(1), value_16);
        let value_17 = self.FoFiBase_getS16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset()) + 40, this.parsedOk());
        self.external.c.memory.set(this.bbox().at(2), value_17);
        let value_18 = self.FoFiBase_getS16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset()) + 42, this.parsedOk());
        self.external.c.memory.set(this.bbox().at(3), value_18);
        let value_19 = self.FoFiBase_getS16BE(this.cast::<FoFiBase>(), self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset()) + 50, this.parsedOk());
        self.external.c.memory.set(this.locaFmt(), value_19);
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        if self.external.c.memory.get(this.openTypeCFF()) == 0 {
            i = self.FoFiTrueType_seekTable(this, c!(b"loca"));
            if self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).len()) < (if self.external.c.memory.get(this.locaFmt()) != 0 { 4 } else { 2 }) {
                self.external.c.memory.set(this.parsedOk(), 0);
                self.external.c.memory.leave(frame);
                return;
            }
            if self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).len()) < (self.external.c.memory.get(this.nGlyphs()) + 1) * (if self.external.c.memory.get(this.locaFmt()) != 0 { 4 } else { 2 }) {
                self.external.c.memory.set(this.nGlyphs(), self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).len()) / (if self.external.c.memory.get(this.locaFmt()) != 0 { 4 } else { 2 }) - 1);
            }
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.external.c.memory.leave(frame);
                return;
            }
        }
        self.FoFiTrueType_readPostTable(this);
        self.external.c.memory.leave(frame);
    }

    fn FoFiTrueType_parseDfont(&mut self, this: Ptr<FoFiTrueType>, fontNum: i32, offset: Ptr<i32>, startPos: Ptr<i32>) {
        let mut resMapOffset: i32 = 0;
        let mut resDataOffset: i32 = 0;
        let mut resTypeListOffset: i32 = 0;
        let mut nTypes: i32 = 0;
        let mut typeTag: i32 = 0;
        let mut nFonts: i32 = 0;
        let mut refListOffset: i32 = 0;
        let mut dataOffset: i32 = 0;
        let mut pos: i32 = 0;
        let mut i: i32 = 0;
        resDataOffset = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), 0, this.parsedOk()) as i32;
        resMapOffset = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), 4, this.parsedOk()) as i32;
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            return;
        }
        resTypeListOffset = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), resMapOffset + 24, this.parsedOk());
        nTypes = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), resMapOffset + 28, this.parsedOk()) + 1;
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            return;
        }
        pos = 0;
        i = 0;
        'repeat: while i < nTypes {
            pos = resMapOffset + resTypeListOffset + 2 + 8 * i;
            typeTag = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), pos, this.parsedOk()) as i32;
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                return;
            }
            if typeTag == 1936092788 {
                break 'repeat;
            }
            i += 1;
        }
        if i >= nTypes {
            self.external.c.memory.set(this.parsedOk(), 0);
            return;
        }
        nFonts = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 4, this.parsedOk()) + 1;
        refListOffset = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos + 6, this.parsedOk());
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            return;
        }
        if fontNum < 0 || fontNum >= nFonts {
            self.external.c.memory.set(this.parsedOk(), 0);
            return;
        }
        pos = resMapOffset + resTypeListOffset + refListOffset + 12 * fontNum;
        dataOffset = (self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), pos + 4, this.parsedOk()) & 16777215) as i32;
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            return;
        }
        self.external.c.memory.set(offset, resDataOffset + dataOffset + 4);
        self.external.c.memory.set(startPos, 0);
    }

    fn FoFiTrueType_parseTTC(&mut self, this: Ptr<FoFiTrueType>, fontNum: i32, pos: Ptr<i32>) {
        let mut nFonts: i32 = 0;
        self.external.c.memory.set(this.isTTC(), 1);
        nFonts = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), 8, this.parsedOk()) as i32;
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            return;
        }
        if fontNum < 0 || fontNum >= nFonts {
            self.external.c.memory.set(this.parsedOk(), 0);
            return;
        }
        let value = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), 12 + 4 * fontNum, this.parsedOk()) as i32;
        self.external.c.memory.set(pos, value);
    }

    fn FoFiTrueType_seekTable(&mut self, this: Ptr<FoFiTrueType>, tag: Ptr<i8>) -> i32 {
        let mut tagI: u32 = 0;
        let mut i: i32 = 0;
        tagI = ((self.external.c.memory.get(tag) as i32 & 255) << 24 | (self.external.c.memory.get(tag.at(1)) as i32 & 255) << 16 | (self.external.c.memory.get(tag.at(2)) as i32 & 255) << 8 | self.external.c.memory.get(tag.at(3)) as i32 & 255) as u32;
        i = 0;
        while i < self.external.c.memory.get(this.nTables()) {
            if self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).tag()) == tagI {
                return i;
            }
            i += 1;
        }
        -1
    }

    fn FoFiTrueType_readPostTable(&mut self, this: Ptr<FoFiTrueType>) {
        let frame = self.external.c.memory.enter();
        let ok = self.external.c.memory.local::<i32>(1);
        let mut name: Ptr<GString> = Ptr::null();
        let mut tablePos: i32 = 0;
        let mut postFmt: i32 = 0;
        let mut stringIdx: i32 = 0;
        let mut stringPos: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut n: i32 = 0;
        let mut m: i32 = 0;
        self.external.c.memory.set(ok, 1);
        i = self.FoFiTrueType_seekTable(this, c!(b"post"));
        if i < 0 {
            self.external.c.memory.leave(frame);
            return;
        }
        tablePos = self.external.c.memory.get(self.external.c.memory.get(this.tables()).at(i).offset());
        postFmt = self.FoFiBase_getU32BE(this.cast::<FoFiBase>(), tablePos, ok) as i32;
        'err: {
            if self.external.c.memory.get(ok) == 0 {
                break 'err;
            }
            if postFmt == 65536 {
                let value = self.GHash_new(1);
                self.external.c.memory.set(this.nameToGID(), value);
                i = 0;
                while i < 258 {
                    let value_2 = self.GString_new_2(self.external.c.memory.get(self.external.c.macGlyphNames.at(i)));
                    self.GHash_add_2(self.external.c.memory.get(this.nameToGID()), value_2, i);
                    i += 1;
                }
            } else if postFmt == 131072 {
                let value_3 = self.GHash_new(1);
                self.external.c.memory.set(this.nameToGID(), value_3);
                n = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), tablePos + 32, ok);
                if self.external.c.memory.get(ok) == 0 {
                    break 'err;
                }
                stringIdx = 0;
                stringPos = tablePos + 34 + 2 * n;
                i = 0;
                while i < n && i < self.external.c.memory.get(this.nGlyphs()) {
                    'step: {
                        self.external.c.memory.set(ok, 1);
                        j = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), tablePos + 34 + 2 * i, ok);
                        if j < 258 {
                            self.GHash_removeInt_2(self.external.c.memory.get(this.nameToGID()), self.external.c.memory.get(self.external.c.macGlyphNames.at(j)));
                            let value_4 = self.GString_new_2(self.external.c.memory.get(self.external.c.macGlyphNames.at(j)));
                            self.GHash_add_2(self.external.c.memory.get(this.nameToGID()), value_4, i);
                        } else {
                            j -= 258;
                            if j != stringIdx {
                                stringIdx = 0;
                                stringPos = tablePos + 34 + 2 * n;
                                while stringIdx < j {
                                    stringIdx += 1;
                                    let value_5 = 1 + self.FoFiBase_getU8(this.cast::<FoFiBase>(), stringPos, ok);
                                    stringPos += value_5;
                                }
                                if self.external.c.memory.get(ok) == 0 {
                                    break 'step;
                                }
                            }
                            m = self.FoFiBase_getU8(this.cast::<FoFiBase>(), stringPos, ok);
                            if self.external.c.memory.get(ok) == 0 || self.FoFiBase_checkRegion(this.cast::<FoFiBase>(), stringPos + 1, m) == 0 {
                                break 'step;
                            }
                            name = self.GString_new_3(self.external.c.memory.get(this.cast::<FoFiBase>().file()).at(stringPos + 1).cast::<i8>(), m);
                            self.GHash_removeInt(self.external.c.memory.get(this.nameToGID()), name);
                            self.GHash_add_2(self.external.c.memory.get(this.nameToGID()), name, i);
                            stringIdx += 1;
                            stringPos += 1 + m;
                        }
                    }
                    i += 1;
                }
            } else if postFmt == 163840 {
                let value_6 = self.GHash_new(1);
                self.external.c.memory.set(this.nameToGID(), value_6);
                i = 0;
                while i < self.external.c.memory.get(this.nGlyphs()) {
                    'step_2: {
                        j = self.FoFiBase_getU8(this.cast::<FoFiBase>(), tablePos + 32 + i, ok);
                        if self.external.c.memory.get(ok) == 0 {
                            break 'step_2;
                        }
                        if j < 258 {
                            self.GHash_removeInt_2(self.external.c.memory.get(this.nameToGID()), self.external.c.memory.get(self.external.c.macGlyphNames.at(j)));
                            let value_7 = self.GString_new_2(self.external.c.memory.get(self.external.c.macGlyphNames.at(j)));
                            self.GHash_add_2(self.external.c.memory.get(this.nameToGID()), value_7, i);
                        }
                    }
                    i += 1;
                }
            }
            self.external.c.memory.leave(frame);
            return;
        }
        if !self.external.c.memory.get(this.nameToGID()).is_null() {
            self.GHash_delete(self.external.c.memory.get(this.nameToGID()));
            self.external.c.memory.set(this.nameToGID(), Ptr::null());
        }
        self.external.c.memory.leave(frame);
    }
}
