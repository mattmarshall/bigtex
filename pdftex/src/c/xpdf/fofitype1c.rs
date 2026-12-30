//! From `FoFiType1C`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn FoFiType1C_make(&mut self, fileA: Ptr<i8>, lenA: i32) -> Ptr<FoFiType1C> {
        let mut ff: Ptr<FoFiType1C> = Ptr::null();
        ff = self.FoFiType1C_new(fileA, lenA, 0);
        if self.FoFiType1C_parse(ff) == 0 {
            self.FoFiType1C_delete(ff);
            return Ptr::null();
        }
        ff
    }

    pub(crate) fn FoFiType1C_getName(&mut self, this: Ptr<FoFiType1C>) -> Ptr<i8> {
        if !self.external.c.memory.get(this.name()).is_null() { self.GString_getCString(self.external.c.memory.get(this.name())) } else { Ptr::null() }
    }

    pub(crate) fn FoFiType1C_getEncoding(&mut self, this: Ptr<FoFiType1C>) -> Ptr<Ptr<i8>> {
        self.external.c.memory.get(this.encoding())
    }

    fn FoFiType1C_new(&mut self, fileA: Ptr<i8>, lenA: i32, freeFileDataA: i32) -> Ptr<FoFiType1C> {
        let made: Ptr<FoFiType1C> = self.external.c.memory.malloc(1192).cast::<FoFiType1C>();
        self.FoFiType1C_init(made, fileA, lenA, freeFileDataA);
        made
    }

    fn FoFiType1C_parse(&mut self, this: Ptr<FoFiType1C>) -> i32 {
        let frame = self.external.c.memory.enter();
        let fdIdx = self.external.c.memory.local::<Type1CIndex>(1);
        let val = self.external.c.memory.local::<Type1CIndexVal>(1);
        let mut i: i32 = 0;
        self.external.c.memory.set(this.parsedOk(), 1);
        if self.external.c.memory.get(this.cast::<FoFiBase>().len()) > 0 && self.external.c.memory.get(self.external.c.memory.get(this.cast::<FoFiBase>().file())) as i32 != b'\x01' as i32 {
            self.external.c.memory.set(this.cast::<FoFiBase>().file(), self.external.c.memory.get(this.cast::<FoFiBase>().file()).at(1));
            self.external.c.memory.set(this.cast::<FoFiBase>().len(), self.external.c.memory.get(this.cast::<FoFiBase>().len()) - 1);
        }
        let value = self.FoFiBase_getU8(this.cast::<FoFiBase>(), 2, this.parsedOk());
        self.FoFiType1C_getIndex(this, value, this.nameIdx(), this.parsedOk());
        self.FoFiType1C_getIndex(this, self.external.c.memory.get(this.nameIdx().endPos()), this.topDictIdx(), this.parsedOk());
        self.FoFiType1C_getIndex(this, self.external.c.memory.get(this.topDictIdx().endPos()), this.stringIdx(), this.parsedOk());
        self.FoFiType1C_getIndex(this, self.external.c.memory.get(this.stringIdx().endPos()), this.gsubrIdx(), this.parsedOk());
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.external.c.memory.set(this.gsubrBias(), if self.external.c.memory.get(this.gsubrIdx().len()) < 1240 { 107 } else { if self.external.c.memory.get(this.gsubrIdx().len()) < 33900 { 1131 } else { 32768 } });
        self.FoFiType1C_getIndexVal(this, this.nameIdx(), 0, val, this.parsedOk());
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        let value_2 = self.GString_new_3(self.external.c.memory.get(this.cast::<FoFiBase>().file()).at(self.external.c.memory.get(val.pos())).cast::<i8>(), self.external.c.memory.get(val.len()));
        self.external.c.memory.set(this.name(), value_2);
        self.FoFiType1C_readTopDict(this);
        if self.external.c.memory.get(this.topDict().firstOp()) == 3102 {
            if self.external.c.memory.get(this.topDict().fdArrayOffset()) == 0 {
                self.external.c.memory.set(this.nFDs(), 1);
                let value_3 = self.gmalloc(592).cast::<Type1CPrivateDict>();
                self.external.c.memory.set(this.privateDicts(), value_3);
                self.FoFiType1C_readPrivateDict(this, 0, 0, self.external.c.memory.get(this.privateDicts()));
            } else {
                self.FoFiType1C_getIndex(this, self.external.c.memory.get(this.topDict().fdArrayOffset()), fdIdx, this.parsedOk());
                if self.external.c.memory.get(this.parsedOk()) == 0 {
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                self.external.c.memory.set(this.nFDs(), self.external.c.memory.get(fdIdx.len()));
                let value_4 = self.gmallocn(self.external.c.memory.get(this.nFDs()), 592).cast::<Type1CPrivateDict>();
                self.external.c.memory.set(this.privateDicts(), value_4);
                i = 0;
                while i < self.external.c.memory.get(this.nFDs()) {
                    self.FoFiType1C_getIndexVal(this, fdIdx, i, val, this.parsedOk());
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    self.FoFiType1C_readFD(this, self.external.c.memory.get(val.pos()), self.external.c.memory.get(val.len()), self.external.c.memory.get(this.privateDicts()).at(i));
                    i += 1;
                }
            }
        } else {
            self.external.c.memory.set(this.nFDs(), 1);
            let value_5 = self.gmalloc(592).cast::<Type1CPrivateDict>();
            self.external.c.memory.set(this.privateDicts(), value_5);
            self.FoFiType1C_readPrivateDict(this, self.external.c.memory.get(this.topDict().privateOffset()), self.external.c.memory.get(this.topDict().privateSize()), self.external.c.memory.get(this.privateDicts()));
        }
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        if self.external.c.memory.get(this.topDict().charStringsOffset()) <= 0 {
            self.external.c.memory.set(this.parsedOk(), 0);
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.FoFiType1C_getIndex(this, self.external.c.memory.get(this.topDict().charStringsOffset()), this.charStringsIdx(), this.parsedOk());
        if self.external.c.memory.get(this.parsedOk()) == 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        self.external.c.memory.set(this.nGlyphs(), self.external.c.memory.get(this.charStringsIdx().len()));
        if self.external.c.memory.get(this.topDict().firstOp()) == 3102 {
            self.FoFiType1C_readFDSelect(this);
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.external.c.memory.leave(frame);
                return 0;
            }
        }
        if self.FoFiType1C_readCharset(this) == 0 {
            self.external.c.memory.set(this.parsedOk(), 0);
            self.external.c.memory.leave(frame);
            return 0;
        }
        if self.external.c.memory.get(this.topDict().firstOp()) != 3092 && self.external.c.memory.get(this.topDict().firstOp()) != 3102 {
            self.FoFiType1C_buildEncoding(this);
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.external.c.memory.leave(frame);
                return 0;
            }
        }
        let result = self.external.c.memory.get(this.parsedOk());
        self.external.c.memory.leave(frame);
        result
    }

    pub(crate) fn FoFiType1C_drop(&mut self, this: Ptr<FoFiType1C>) {
        self.external.c.memory.set(this.cast::<FoFiBase>().class(), 34);
        let mut i: i32 = 0;
        if !self.external.c.memory.get(this.name()).is_null() {
            self.GString_delete(self.external.c.memory.get(this.name()));
        }
        if !self.external.c.memory.get(this.encoding()).is_null() && self.external.c.memory.get(this.encoding()) != self.external.c.fofiType1StandardEncoding && self.external.c.memory.get(this.encoding()) != self.external.c.fofiType1ExpertEncoding {
            i = 0;
            while i < 256 {
                self.gfree(self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(i)).cast::<Void>());
                i += 1;
            }
            self.gfree(self.external.c.memory.get(this.encoding()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.privateDicts()).is_null() {
            self.gfree(self.external.c.memory.get(this.privateDicts()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.fdSelect()).is_null() {
            self.gfree(self.external.c.memory.get(this.fdSelect()).cast::<Void>());
        }
        if !self.external.c.memory.get(this.charset()).is_null() && self.external.c.memory.get(this.charset()) != self.external.c.fofiType1CISOAdobeCharset && self.external.c.memory.get(this.charset()) != self.external.c.fofiType1CExpertCharset && self.external.c.memory.get(this.charset()) != self.external.c.fofiType1CExpertSubsetCharset {
            self.gfree(self.external.c.memory.get(this.charset()).cast::<Void>());
        }
        self.FoFiBase_drop(this.cast::<FoFiBase>());
    }

    fn FoFiType1C_init(&mut self, this: Ptr<FoFiType1C>, fileA: Ptr<i8>, lenA: i32, freeFileDataA: i32) {
        self.FoFiBase_init(this.cast::<FoFiBase>(), fileA, lenA, freeFileDataA);
        self.external.c.memory.set(this.cast::<FoFiBase>().class(), 34);
        self.external.c.memory.set(this.name(), Ptr::null());
        self.external.c.memory.set(this.encoding(), Ptr::null());
        self.external.c.memory.set(this.privateDicts(), Ptr::null());
        self.external.c.memory.set(this.fdSelect(), Ptr::null());
        self.external.c.memory.set(this.charset(), Ptr::null());
    }

    fn FoFiType1C_getIndex(&mut self, this: Ptr<FoFiType1C>, pos: i32, idx: Ptr<Type1CIndex>, ok: Ptr<i32>) {
        self.external.c.memory.set(idx.pos(), pos);
        let value = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, ok);
        self.external.c.memory.set(idx.len(), value);
        if self.external.c.memory.get(idx.len()) == 0 {
            self.external.c.memory.set(idx.offSize(), 0);
            let value_2 = pos + 2;
            self.external.c.memory.set(idx.endPos(), value_2);
            self.external.c.memory.set(idx.startPos(), value_2);
        } else {
            let value_3 = self.FoFiBase_getU8(this.cast::<FoFiBase>(), pos + 2, ok);
            self.external.c.memory.set(idx.offSize(), value_3);
            if self.external.c.memory.get(idx.offSize()) < 1 || self.external.c.memory.get(idx.offSize()) > 4 {
                self.external.c.memory.set(ok, 0);
            }
            self.external.c.memory.set(idx.startPos(), pos + 3 + (self.external.c.memory.get(idx.len()) + 1) * self.external.c.memory.get(idx.offSize()) - 1);
            if self.external.c.memory.get(idx.startPos()) < 0 || self.external.c.memory.get(idx.startPos()) >= self.external.c.memory.get(this.cast::<FoFiBase>().len()) {
                self.external.c.memory.set(ok, 0);
            }
            let value_4 = (self.external.c.memory.get(idx.startPos()) as u32).wrapping_add(self.FoFiBase_getUVarBE(this.cast::<FoFiBase>(), pos + 3 + self.external.c.memory.get(idx.len()) * self.external.c.memory.get(idx.offSize()), self.external.c.memory.get(idx.offSize()), ok)) as i32;
            self.external.c.memory.set(idx.endPos(), value_4);
            if self.external.c.memory.get(idx.endPos()) < self.external.c.memory.get(idx.startPos()) || self.external.c.memory.get(idx.endPos()) > self.external.c.memory.get(this.cast::<FoFiBase>().len()) {
                self.external.c.memory.set(ok, 0);
            }
        }
    }

    fn FoFiType1C_getIndexVal(&mut self, this: Ptr<FoFiType1C>, idx: Ptr<Type1CIndex>, i: i32, val: Ptr<Type1CIndexVal>, ok: Ptr<i32>) {
        let mut pos0: i32 = 0;
        let mut pos1: i32 = 0;
        if i < 0 || i >= self.external.c.memory.get(idx.len()) {
            self.external.c.memory.set(val.pos(), 0);
            self.external.c.memory.set(val.len(), 0);
            self.external.c.memory.set(ok, 0);
            return;
        }
        pos0 = (self.external.c.memory.get(idx.startPos()) as u32).wrapping_add(self.FoFiBase_getUVarBE(this.cast::<FoFiBase>(), self.external.c.memory.get(idx.pos()) + 3 + i * self.external.c.memory.get(idx.offSize()), self.external.c.memory.get(idx.offSize()), ok)) as i32;
        pos1 = (self.external.c.memory.get(idx.startPos()) as u32).wrapping_add(self.FoFiBase_getUVarBE(this.cast::<FoFiBase>(), self.external.c.memory.get(idx.pos()) + 3 + (i + 1) * self.external.c.memory.get(idx.offSize()), self.external.c.memory.get(idx.offSize()), ok)) as i32;
        if pos0 < self.external.c.memory.get(idx.startPos()) || pos0 > self.external.c.memory.get(idx.endPos()) || pos1 <= self.external.c.memory.get(idx.startPos()) || pos1 > self.external.c.memory.get(idx.endPos()) || pos1 < pos0 {
            self.external.c.memory.set(ok, 0);
        }
        self.external.c.memory.set(val.pos(), pos0);
        self.external.c.memory.set(val.len(), pos1 - pos0);
    }

    fn FoFiType1C_readTopDict(&mut self, this: Ptr<FoFiType1C>) {
        let frame = self.external.c.memory.enter();
        let topDictPtr = self.external.c.memory.local::<Type1CIndexVal>(1);
        let mut pos: i32 = 0;
        self.external.c.memory.set(this.topDict().firstOp(), -1);
        self.external.c.memory.set(this.topDict().versionSID(), 0);
        self.external.c.memory.set(this.topDict().noticeSID(), 0);
        self.external.c.memory.set(this.topDict().copyrightSID(), 0);
        self.external.c.memory.set(this.topDict().fullNameSID(), 0);
        self.external.c.memory.set(this.topDict().familyNameSID(), 0);
        self.external.c.memory.set(this.topDict().weightSID(), 0);
        self.external.c.memory.set(this.topDict().isFixedPitch(), 0);
        self.external.c.memory.set(this.topDict().italicAngle(), 0.0);
        self.external.c.memory.set(this.topDict().underlinePosition(), -100.0);
        self.external.c.memory.set(this.topDict().underlineThickness(), 50.0);
        self.external.c.memory.set(this.topDict().paintType(), 0);
        self.external.c.memory.set(this.topDict().charstringType(), 2);
        self.external.c.memory.set(this.topDict().fontMatrix(), 0.001);
        self.external.c.memory.set(this.topDict().fontMatrix().at(1), 0.0);
        self.external.c.memory.set(this.topDict().fontMatrix().at(2), 0.0);
        self.external.c.memory.set(this.topDict().fontMatrix().at(3), 0.001);
        self.external.c.memory.set(this.topDict().fontMatrix().at(4), 0.0);
        self.external.c.memory.set(this.topDict().fontMatrix().at(5), 0.0);
        self.external.c.memory.set(this.topDict().hasFontMatrix(), 0);
        self.external.c.memory.set(this.topDict().uniqueID(), 0);
        self.external.c.memory.set(this.topDict().fontBBox(), 0.0);
        self.external.c.memory.set(this.topDict().fontBBox().at(1), 0.0);
        self.external.c.memory.set(this.topDict().fontBBox().at(2), 0.0);
        self.external.c.memory.set(this.topDict().fontBBox().at(3), 0.0);
        self.external.c.memory.set(this.topDict().strokeWidth(), 0.0);
        self.external.c.memory.set(this.topDict().charsetOffset(), 0);
        self.external.c.memory.set(this.topDict().encodingOffset(), 0);
        self.external.c.memory.set(this.topDict().charStringsOffset(), 0);
        self.external.c.memory.set(this.topDict().privateSize(), 0);
        self.external.c.memory.set(this.topDict().privateOffset(), 0);
        self.external.c.memory.set(this.topDict().registrySID(), 0);
        self.external.c.memory.set(this.topDict().orderingSID(), 0);
        self.external.c.memory.set(this.topDict().supplement(), 0);
        self.external.c.memory.set(this.topDict().fdArrayOffset(), 0);
        self.external.c.memory.set(this.topDict().fdSelectOffset(), 0);
        self.FoFiType1C_getIndexVal(this, this.topDictIdx(), 0, topDictPtr, this.parsedOk());
        pos = self.external.c.memory.get(topDictPtr.pos());
        self.external.c.memory.set(this.nOps(), 0);
        while pos < self.external.c.memory.get(topDictPtr.pos()) + self.external.c.memory.get(topDictPtr.len()) {
            pos = self.FoFiType1C_getOp(this, pos, 0, this.parsedOk());
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                break;
            }
            if self.external.c.memory.get(this.ops().at(self.external.c.memory.get(this.nOps()) - 1).kind()) as i32 == 0 {
                self.external.c.memory.set(this.nOps(), self.external.c.memory.get(this.nOps()) - 1);
                if self.external.c.memory.get(this.topDict().firstOp()) < 0 {
                    self.external.c.memory.set(this.topDict().firstOp(), self.external.c.memory.get(this.ops().at(self.external.c.memory.get(this.nOps())).either().op()));
                }
                match self.external.c.memory.get(this.ops().at(self.external.c.memory.get(this.nOps())).either().op()) {
                    0 => {
                        let value = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().versionSID(), value);
                    }
                    1 => {
                        let value_2 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().noticeSID(), value_2);
                    }
                    3072 => {
                        let value_3 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().copyrightSID(), value_3);
                    }
                    2 => {
                        let value_4 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().fullNameSID(), value_4);
                    }
                    3 => {
                        let value_5 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().familyNameSID(), value_5);
                    }
                    4 => {
                        let value_6 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().weightSID(), value_6);
                    }
                    3073 => {
                        let value_7 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().isFixedPitch(), value_7);
                    }
                    3074 => {
                        let value_8 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(this.topDict().italicAngle(), value_8);
                    }
                    3075 => {
                        let value_9 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(this.topDict().underlinePosition(), value_9);
                    }
                    3076 => {
                        let value_10 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(this.topDict().underlineThickness(), value_10);
                    }
                    3077 => {
                        let value_11 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().paintType(), value_11);
                    }
                    3078 => {
                        let value_12 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().charstringType(), value_12);
                    }
                    3079 => {
                        let value_13 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(this.topDict().fontMatrix(), value_13);
                        let value_14 = self.Type1COp_toFloat(this.ops().at(1));
                        self.external.c.memory.set(this.topDict().fontMatrix().at(1), value_14);
                        let value_15 = self.Type1COp_toFloat(this.ops().at(2));
                        self.external.c.memory.set(this.topDict().fontMatrix().at(2), value_15);
                        let value_16 = self.Type1COp_toFloat(this.ops().at(3));
                        self.external.c.memory.set(this.topDict().fontMatrix().at(3), value_16);
                        let value_17 = self.Type1COp_toFloat(this.ops().at(4));
                        self.external.c.memory.set(this.topDict().fontMatrix().at(4), value_17);
                        let value_18 = self.Type1COp_toFloat(this.ops().at(5));
                        self.external.c.memory.set(this.topDict().fontMatrix().at(5), value_18);
                        self.external.c.memory.set(this.topDict().hasFontMatrix(), 1);
                    }
                    13 => {
                        let value_19 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().uniqueID(), value_19);
                    }
                    5 => {
                        let value_20 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(this.topDict().fontBBox(), value_20);
                        let value_21 = self.Type1COp_toFloat(this.ops().at(1));
                        self.external.c.memory.set(this.topDict().fontBBox().at(1), value_21);
                        let value_22 = self.Type1COp_toFloat(this.ops().at(2));
                        self.external.c.memory.set(this.topDict().fontBBox().at(2), value_22);
                        let value_23 = self.Type1COp_toFloat(this.ops().at(3));
                        self.external.c.memory.set(this.topDict().fontBBox().at(3), value_23);
                    }
                    3080 => {
                        let value_24 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(this.topDict().strokeWidth(), value_24);
                    }
                    15 => {
                        let value_25 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().charsetOffset(), value_25);
                    }
                    16 => {
                        let value_26 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().encodingOffset(), value_26);
                    }
                    17 => {
                        let value_27 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().charStringsOffset(), value_27);
                    }
                    18 => {
                        let value_28 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().privateSize(), value_28);
                        let value_29 = self.Type1COp_toInt(this.ops().at(1));
                        self.external.c.memory.set(this.topDict().privateOffset(), value_29);
                    }
                    3102 => {
                        let value_30 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().registrySID(), value_30);
                        let value_31 = self.Type1COp_toInt(this.ops().at(1));
                        self.external.c.memory.set(this.topDict().orderingSID(), value_31);
                        let value_32 = self.Type1COp_toInt(this.ops().at(2));
                        self.external.c.memory.set(this.topDict().supplement(), value_32);
                    }
                    3108 => {
                        let value_33 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().fdArrayOffset(), value_33);
                    }
                    3109 => {
                        let value_34 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(this.topDict().fdSelectOffset(), value_34);
                    }
                    _ => {}
                }
                self.external.c.memory.set(this.nOps(), 0);
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn FoFiType1C_readPrivateDict(&mut self, this: Ptr<FoFiType1C>, offset: i32, length: i32, pDict: Ptr<Type1CPrivateDict>) {
        let mut pos: i32 = 0;
        self.external.c.memory.set(pDict.hasFontMatrix(), 0);
        self.external.c.memory.set(pDict.nBlueValues(), 0);
        self.external.c.memory.set(pDict.nOtherBlues(), 0);
        self.external.c.memory.set(pDict.nFamilyBlues(), 0);
        self.external.c.memory.set(pDict.nFamilyOtherBlues(), 0);
        self.external.c.memory.set(pDict.blueScale(), 0.039625);
        self.external.c.memory.set(pDict.blueShift(), 7);
        self.external.c.memory.set(pDict.blueFuzz(), 1);
        self.external.c.memory.set(pDict.hasStdHW(), 0);
        self.external.c.memory.set(pDict.hasStdVW(), 0);
        self.external.c.memory.set(pDict.nStemSnapH(), 0);
        self.external.c.memory.set(pDict.nStemSnapV(), 0);
        self.external.c.memory.set(pDict.hasForceBold(), 0);
        self.external.c.memory.set(pDict.forceBoldThreshold(), 0.0);
        self.external.c.memory.set(pDict.languageGroup(), 0);
        self.external.c.memory.set(pDict.expansionFactor(), 0.059999999999999998);
        self.external.c.memory.set(pDict.initialRandomSeed(), 0);
        self.external.c.memory.set(pDict.subrsOffset(), 0);
        self.external.c.memory.set(pDict.defaultWidthX(), 0.0);
        self.external.c.memory.set(pDict.defaultWidthXInt(), 1);
        self.external.c.memory.set(pDict.nominalWidthX(), 0.0);
        self.external.c.memory.set(pDict.nominalWidthXInt(), 1);
        if offset == 0 || length == 0 {
            return;
        }
        pos = offset;
        self.external.c.memory.set(this.nOps(), 0);
        while pos < offset + length {
            pos = self.FoFiType1C_getOp(this, pos, 0, this.parsedOk());
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                break;
            }
            if self.external.c.memory.get(this.ops().at(self.external.c.memory.get(this.nOps()) - 1).kind()) as i32 == 0 {
                self.external.c.memory.set(this.nOps(), self.external.c.memory.get(this.nOps()) - 1);
                match self.external.c.memory.get(this.ops().at(self.external.c.memory.get(this.nOps())).either().op()) {
                    6 => {
                        let value = self.FoFiType1C_getDeltaIntArray(this, pDict.blueValues(), 14);
                        self.external.c.memory.set(pDict.nBlueValues(), value);
                    }
                    7 => {
                        let value_2 = self.FoFiType1C_getDeltaIntArray(this, pDict.otherBlues(), 10);
                        self.external.c.memory.set(pDict.nOtherBlues(), value_2);
                    }
                    8 => {
                        let value_3 = self.FoFiType1C_getDeltaIntArray(this, pDict.familyBlues(), 14);
                        self.external.c.memory.set(pDict.nFamilyBlues(), value_3);
                    }
                    9 => {
                        let value_4 = self.FoFiType1C_getDeltaIntArray(this, pDict.familyOtherBlues(), 10);
                        self.external.c.memory.set(pDict.nFamilyOtherBlues(), value_4);
                    }
                    3081 => {
                        let value_5 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(pDict.blueScale(), value_5);
                    }
                    3082 => {
                        let value_6 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(pDict.blueShift(), value_6);
                    }
                    3083 => {
                        let value_7 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(pDict.blueFuzz(), value_7);
                    }
                    10 => {
                        let value_8 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(pDict.stdHW(), value_8);
                        self.external.c.memory.set(pDict.hasStdHW(), 1);
                    }
                    11 => {
                        let value_9 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(pDict.stdVW(), value_9);
                        self.external.c.memory.set(pDict.hasStdVW(), 1);
                    }
                    3084 => {
                        let value_10 = self.FoFiType1C_getDeltaFPArray(this, pDict.stemSnapH(), 12);
                        self.external.c.memory.set(pDict.nStemSnapH(), value_10);
                    }
                    3085 => {
                        let value_11 = self.FoFiType1C_getDeltaFPArray(this, pDict.stemSnapV(), 12);
                        self.external.c.memory.set(pDict.nStemSnapV(), value_11);
                    }
                    3086 => {
                        let value_12 = i32::from(self.Type1COp_isZero(this.ops()) == 0);
                        self.external.c.memory.set(pDict.forceBold(), value_12);
                        self.external.c.memory.set(pDict.hasForceBold(), 1);
                    }
                    3087 => {
                        let value_13 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(pDict.forceBoldThreshold(), value_13);
                    }
                    3089 => {
                        let value_14 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(pDict.languageGroup(), value_14);
                    }
                    3090 => {
                        let value_15 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(pDict.expansionFactor(), value_15);
                    }
                    3091 => {
                        let value_16 = self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(pDict.initialRandomSeed(), value_16);
                    }
                    19 => {
                        let value_17 = offset + self.Type1COp_toInt(this.ops());
                        self.external.c.memory.set(pDict.subrsOffset(), value_17);
                    }
                    20 => {
                        let value_18 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(pDict.defaultWidthX(), value_18);
                        self.external.c.memory.set(pDict.defaultWidthXInt(), i32::from(self.external.c.memory.get(this.ops().kind()) as i32 == 1));
                    }
                    21 => {
                        let value_19 = self.Type1COp_toFloat(this.ops());
                        self.external.c.memory.set(pDict.nominalWidthX(), value_19);
                        self.external.c.memory.set(pDict.nominalWidthXInt(), i32::from(self.external.c.memory.get(this.ops().kind()) as i32 == 1));
                    }
                    _ => {}
                }
                self.external.c.memory.set(this.nOps(), 0);
            }
        }
    }

    fn FoFiType1C_readFD(&mut self, this: Ptr<FoFiType1C>, offset: i32, length: i32, pDict: Ptr<Type1CPrivateDict>) {
        let frame = self.external.c.memory.enter();
        let fontMatrix = self.external.c.memory.local::<f64>(6);
        let mut pos: i32 = 0;
        let mut pSize: i32 = 0;
        let mut pOffset: i32 = 0;
        let mut hasFontMatrix: i32 = 0;
        hasFontMatrix = 0;
        let value = 0.0;
        self.external.c.memory.set(fontMatrix.at(2), value);
        let value_2 = value;
        self.external.c.memory.set(fontMatrix.at(1), value_2);
        self.external.c.memory.set(fontMatrix, value_2);
        let value_3 = 0.0;
        self.external.c.memory.set(fontMatrix.at(5), value_3);
        let value_4 = value_3;
        self.external.c.memory.set(fontMatrix.at(4), value_4);
        self.external.c.memory.set(fontMatrix.at(3), value_4);
        pOffset = 0;
        pSize = pOffset;
        pos = offset;
        self.external.c.memory.set(this.nOps(), 0);
        while pos < offset + length {
            pos = self.FoFiType1C_getOp(this, pos, 0, this.parsedOk());
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.external.c.memory.leave(frame);
                return;
            }
            if self.external.c.memory.get(this.ops().at(self.external.c.memory.get(this.nOps()) - 1).kind()) as i32 == 0 {
                if self.external.c.memory.get(this.ops().at(self.external.c.memory.get(this.nOps()) - 1).either().op()) == 18 {
                    if self.external.c.memory.get(this.nOps()) < 3 {
                        self.external.c.memory.set(this.parsedOk(), 0);
                        self.external.c.memory.leave(frame);
                        return;
                    }
                    pSize = self.Type1COp_toInt(this.ops());
                    pOffset = self.Type1COp_toInt(this.ops().at(1));
                    break;
                } else if self.external.c.memory.get(this.ops().at(self.external.c.memory.get(this.nOps()) - 1).either().op()) == 3079 {
                    let value_5 = self.Type1COp_toFloat(this.ops());
                    self.external.c.memory.set(fontMatrix, value_5);
                    let value_6 = self.Type1COp_toFloat(this.ops().at(1));
                    self.external.c.memory.set(fontMatrix.at(1), value_6);
                    let value_7 = self.Type1COp_toFloat(this.ops().at(2));
                    self.external.c.memory.set(fontMatrix.at(2), value_7);
                    let value_8 = self.Type1COp_toFloat(this.ops().at(3));
                    self.external.c.memory.set(fontMatrix.at(3), value_8);
                    let value_9 = self.Type1COp_toFloat(this.ops().at(4));
                    self.external.c.memory.set(fontMatrix.at(4), value_9);
                    let value_10 = self.Type1COp_toFloat(this.ops().at(5));
                    self.external.c.memory.set(fontMatrix.at(5), value_10);
                    hasFontMatrix = 1;
                }
                self.external.c.memory.set(this.nOps(), 0);
            }
        }
        self.FoFiType1C_readPrivateDict(this, pOffset, pSize, pDict);
        if hasFontMatrix != 0 {
            self.external.c.memory.set(pDict.fontMatrix(), self.external.c.memory.get(fontMatrix));
            self.external.c.memory.set(pDict.fontMatrix().at(1), self.external.c.memory.get(fontMatrix.at(1)));
            self.external.c.memory.set(pDict.fontMatrix().at(2), self.external.c.memory.get(fontMatrix.at(2)));
            self.external.c.memory.set(pDict.fontMatrix().at(3), self.external.c.memory.get(fontMatrix.at(3)));
            self.external.c.memory.set(pDict.fontMatrix().at(4), self.external.c.memory.get(fontMatrix.at(4)));
            self.external.c.memory.set(pDict.fontMatrix().at(5), self.external.c.memory.get(fontMatrix.at(5)));
            self.external.c.memory.set(pDict.hasFontMatrix(), 1);
        }
        self.external.c.memory.leave(frame);
    }

    fn FoFiType1C_readFDSelect(&mut self, this: Ptr<FoFiType1C>) {
        let mut fdSelectFmt: i32 = 0;
        let mut pos: i32 = 0;
        let mut nRanges: i32 = 0;
        let mut gid0: i32 = 0;
        let mut gid1: i32 = 0;
        let mut fd: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let value = self.gmalloc(self.external.c.memory.get(this.nGlyphs())).cast::<u8>();
        self.external.c.memory.set(this.fdSelect(), value);
        i = 0;
        while i < self.external.c.memory.get(this.nGlyphs()) {
            self.external.c.memory.set(self.external.c.memory.get(this.fdSelect()).at(i), 0);
            i += 1;
        }
        if self.external.c.memory.get(this.topDict().fdSelectOffset()) != 0 {
            pos = self.external.c.memory.get(this.topDict().fdSelectOffset());
            let old = pos;
            pos += 1;
            fdSelectFmt = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old, this.parsedOk());
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                return;
            }
            if fdSelectFmt == 0 {
                if self.FoFiBase_checkRegion(this.cast::<FoFiBase>(), pos, self.external.c.memory.get(this.nGlyphs())) == 0 {
                    self.external.c.memory.set(this.parsedOk(), 0);
                    return;
                }
                gid0 = 0;
                while gid0 < self.external.c.memory.get(this.nGlyphs()) {
                    if self.external.c.memory.get(self.external.c.memory.get(this.cast::<FoFiBase>().file()).at(pos + gid0)) as i32 >= self.external.c.memory.get(this.nFDs()) {
                        self.external.c.memory.set(this.parsedOk(), 0);
                        return;
                    }
                    self.external.c.memory.set(self.external.c.memory.get(this.fdSelect()).at(gid0), self.external.c.memory.get(self.external.c.memory.get(this.cast::<FoFiBase>().file()).at(pos + gid0)));
                    gid0 += 1;
                }
            } else if fdSelectFmt == 3 {
                nRanges = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, this.parsedOk());
                pos += 2;
                gid0 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, this.parsedOk());
                pos += 2;
                i = 1;
                while i <= nRanges {
                    let old_2 = pos;
                    pos += 1;
                    fd = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_2, this.parsedOk());
                    gid1 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, this.parsedOk());
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        return;
                    }
                    pos += 2;
                    if gid0 > gid1 || gid1 > self.external.c.memory.get(this.nGlyphs()) || fd >= self.external.c.memory.get(this.nFDs()) {
                        self.external.c.memory.set(this.parsedOk(), 0);
                        return;
                    }
                    j = gid0;
                    while j < gid1 {
                        self.external.c.memory.set(self.external.c.memory.get(this.fdSelect()).at(j), fd as u8);
                        j += 1;
                    }
                    gid0 = gid1;
                    i += 1;
                }
            }
        }
    }

    fn FoFiType1C_readCharset(&mut self, this: Ptr<FoFiType1C>) -> i32 {
        let mut charsetFormat: i32 = 0;
        let mut c: i32 = 0;
        let mut pos: i32 = 0;
        let mut nLeft: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if self.external.c.memory.get(this.topDict().charsetOffset()) == 0 {
            self.external.c.memory.set(this.charset(), self.external.c.fofiType1CISOAdobeCharset);
            if self.external.c.memory.get(this.nGlyphs()) > 229 {
                self.external.c.memory.set(this.nGlyphs(), 229);
            }
        } else if self.external.c.memory.get(this.topDict().charsetOffset()) == 1 {
            self.external.c.memory.set(this.charset(), self.external.c.fofiType1CExpertCharset);
            if self.external.c.memory.get(this.nGlyphs()) > 166 {
                self.external.c.memory.set(this.nGlyphs(), 166);
            }
        } else if self.external.c.memory.get(this.topDict().charsetOffset()) == 2 {
            self.external.c.memory.set(this.charset(), self.external.c.fofiType1CExpertSubsetCharset);
            if self.external.c.memory.get(this.nGlyphs()) > 87 {
                self.external.c.memory.set(this.nGlyphs(), 87);
            }
        } else {
            let value = self.gmallocn(self.external.c.memory.get(this.nGlyphs()), 2).cast::<u16>();
            self.external.c.memory.set(this.charset(), value);
            i = 0;
            while i < self.external.c.memory.get(this.nGlyphs()) {
                self.external.c.memory.set(self.external.c.memory.get(this.charset()).at(i), 0);
                i += 1;
            }
            pos = self.external.c.memory.get(this.topDict().charsetOffset());
            let old = pos;
            pos += 1;
            charsetFormat = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old, this.parsedOk());
            if charsetFormat == 0 {
                i = 1;
                'repeat: while i < self.external.c.memory.get(this.nGlyphs()) {
                    let value_2 = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, this.parsedOk()) as u16;
                    self.external.c.memory.set(self.external.c.memory.get(this.charset()).at(i), value_2);
                    pos += 2;
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        break 'repeat;
                    }
                    i += 1;
                }
            } else if charsetFormat == 1 {
                i = 1;
                while i < self.external.c.memory.get(this.nGlyphs()) {
                    c = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, this.parsedOk());
                    pos += 2;
                    let old_2 = pos;
                    pos += 1;
                    nLeft = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_2, this.parsedOk());
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        break;
                    }
                    j = 0;
                    while j <= nLeft && i < self.external.c.memory.get(this.nGlyphs()) {
                        let old_3 = c;
                        c += 1;
                        let old_4 = i;
                        i += 1;
                        self.external.c.memory.set(self.external.c.memory.get(this.charset()).at(old_4), old_3 as u16);
                        j += 1;
                    }
                }
            } else if charsetFormat == 2 {
                i = 1;
                while i < self.external.c.memory.get(this.nGlyphs()) {
                    c = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, this.parsedOk());
                    pos += 2;
                    nLeft = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, this.parsedOk());
                    pos += 2;
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        break;
                    }
                    j = 0;
                    while j <= nLeft && i < self.external.c.memory.get(this.nGlyphs()) {
                        let old_5 = c;
                        c += 1;
                        let old_6 = i;
                        i += 1;
                        self.external.c.memory.set(self.external.c.memory.get(this.charset()).at(old_6), old_5 as u16);
                        j += 1;
                    }
                }
            }
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.gfree(self.external.c.memory.get(this.charset()).cast::<Void>());
                self.external.c.memory.set(this.charset(), Ptr::null());
                return 0;
            }
        }
        1
    }

    fn FoFiType1C_buildEncoding(&mut self, this: Ptr<FoFiType1C>) {
        let frame = self.external.c.memory.enter();
        let buf = self.external.c.memory.local::<i8>(256);
        let mut nCodes: i32 = 0;
        let mut nRanges: i32 = 0;
        let mut encFormat: i32 = 0;
        let mut pos: i32 = 0;
        let mut c: i32 = 0;
        let mut sid: i32 = 0;
        let mut nLeft: i32 = 0;
        let mut nSups: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if self.external.c.memory.get(this.topDict().encodingOffset()) == 0 {
            self.external.c.memory.set(this.encoding(), self.external.c.fofiType1StandardEncoding);
        } else if self.external.c.memory.get(this.topDict().encodingOffset()) == 1 {
            self.external.c.memory.set(this.encoding(), self.external.c.fofiType1ExpertEncoding);
        } else {
            let value = self.gmallocn(256, 8).cast::<Ptr<i8>>();
            self.external.c.memory.set(this.encoding(), value);
            i = 0;
            while i < 256 {
                self.external.c.memory.set(self.external.c.memory.get(this.encoding()).at(i), Ptr::null());
                i += 1;
            }
            pos = self.external.c.memory.get(this.topDict().encodingOffset());
            let old = pos;
            pos += 1;
            encFormat = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old, this.parsedOk());
            if self.external.c.memory.get(this.parsedOk()) == 0 {
                self.external.c.memory.leave(frame);
                return;
            }
            if encFormat & 127 == 0 {
                let old_2 = pos;
                pos += 1;
                nCodes = 1 + self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_2, this.parsedOk());
                if self.external.c.memory.get(this.parsedOk()) == 0 {
                    self.external.c.memory.leave(frame);
                    return;
                }
                if nCodes > self.external.c.memory.get(this.nGlyphs()) {
                    nCodes = self.external.c.memory.get(this.nGlyphs());
                }
                i = 1;
                while i < nCodes {
                    let old_3 = pos;
                    pos += 1;
                    c = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_3, this.parsedOk());
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        self.external.c.memory.leave(frame);
                        return;
                    }
                    if !self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(c)).is_null() {
                        self.gfree(self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(c)).cast::<Void>());
                    }
                    let value_2 = self.FoFiType1C_getString(this, self.external.c.memory.get(self.external.c.memory.get(this.charset()).at(i)) as i32, buf, this.parsedOk());
                    let value_3 = self.copyString(value_2);
                    self.external.c.memory.set(self.external.c.memory.get(this.encoding()).at(c), value_3);
                    i += 1;
                }
            } else if encFormat & 127 == 1 {
                let old_4 = pos;
                pos += 1;
                nRanges = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_4, this.parsedOk());
                if self.external.c.memory.get(this.parsedOk()) == 0 {
                    self.external.c.memory.leave(frame);
                    return;
                }
                nCodes = 1;
                i = 0;
                while i < nRanges {
                    let old_5 = pos;
                    pos += 1;
                    c = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_5, this.parsedOk());
                    let old_6 = pos;
                    pos += 1;
                    nLeft = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_6, this.parsedOk());
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        self.external.c.memory.leave(frame);
                        return;
                    }
                    j = 0;
                    while j <= nLeft && nCodes < self.external.c.memory.get(this.nGlyphs()) {
                        if c < 256 {
                            if !self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(c)).is_null() {
                                self.gfree(self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(c)).cast::<Void>());
                            }
                            let value_4 = self.FoFiType1C_getString(this, self.external.c.memory.get(self.external.c.memory.get(this.charset()).at(nCodes)) as i32, buf, this.parsedOk());
                            let value_5 = self.copyString(value_4);
                            self.external.c.memory.set(self.external.c.memory.get(this.encoding()).at(c), value_5);
                        }
                        nCodes += 1;
                        c += 1;
                        j += 1;
                    }
                    i += 1;
                }
            }
            if encFormat & 128 != 0 {
                let old_7 = pos;
                pos += 1;
                nSups = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_7, this.parsedOk());
                if self.external.c.memory.get(this.parsedOk()) == 0 {
                    self.external.c.memory.leave(frame);
                    return;
                }
                i = 0;
                while i < nSups {
                    let old_8 = pos;
                    pos += 1;
                    c = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_8, this.parsedOk());
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        self.external.c.memory.leave(frame);
                        return;
                    }
                    sid = self.FoFiBase_getU16BE(this.cast::<FoFiBase>(), pos, this.parsedOk());
                    pos += 2;
                    if self.external.c.memory.get(this.parsedOk()) == 0 {
                        self.external.c.memory.leave(frame);
                        return;
                    }
                    if !self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(c)).is_null() {
                        self.gfree(self.external.c.memory.get(self.external.c.memory.get(this.encoding()).at(c)).cast::<Void>());
                    }
                    let value_6 = self.FoFiType1C_getString(this, sid, buf, this.parsedOk());
                    let value_7 = self.copyString(value_6);
                    self.external.c.memory.set(self.external.c.memory.get(this.encoding()).at(c), value_7);
                    i += 1;
                }
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn FoFiType1C_getOp(&mut self, this: Ptr<FoFiType1C>, mut pos: i32, charstring: i32, ok: Ptr<i32>) -> i32 {
        let frame = self.external.c.memory.enter();
        let op = self.external.c.memory.local::<Type1COp>(1);
        let buf = self.external.c.memory.local::<i8>(65);
        let mut b0: i32 = 0;
        let mut b1: i32 = 0;
        let mut nyb0: i32 = 0;
        let mut nyb1: i32 = 0;
        let mut x: i32 = 0;
        let mut i: i32 = 0;
        let old = pos;
        pos += 1;
        b0 = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old, ok);
        if b0 == 28 {
            let old_2 = pos;
            pos += 1;
            x = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_2, ok);
            let old_3 = pos;
            pos += 1;
            x = x << 8 | self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_3, ok);
            if x & 32768 != 0 {
                x |= -65536;
            }
            self.external.c.memory.set(op.kind(), 1);
            self.external.c.memory.set(op.either().intgr(), x);
        } else if charstring == 0 && b0 == 29 {
            let old_4 = pos;
            pos += 1;
            x = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_4, ok);
            let old_5 = pos;
            pos += 1;
            x = x << 8 | self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_5, ok);
            let old_6 = pos;
            pos += 1;
            x = x << 8 | self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_6, ok);
            let old_7 = pos;
            pos += 1;
            x = x << 8 | self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_7, ok);
            if x as u32 & 2147483648 != 0 {
                x = (x as u32 | 0) as i32;
            }
            self.external.c.memory.set(op.kind(), 1);
            self.external.c.memory.set(op.either().intgr(), x);
        } else if charstring == 0 && b0 == 30 {
            i = 0;
            'repeat: loop {
                let old_8 = pos;
                pos += 1;
                b1 = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_8, ok);
                nyb0 = b1 >> 4;
                nyb1 = b1 & 15;
                if nyb0 == 15 {
                    break 'repeat;
                }
                let old_9 = i;
                i += 1;
                self.external.c.memory.set(buf.at(old_9), self.external.c.memory.get(self.external.c.FoFiType1C_getOp_nybChars.at(nyb0)));
                if i == 64 {
                    break 'repeat;
                }
                if nyb0 == 12 {
                    let old_10 = i;
                    i += 1;
                    self.external.c.memory.set(buf.at(old_10), b'-' as i8);
                }
                if i == 64 {
                    break 'repeat;
                }
                if nyb1 == 15 {
                    break 'repeat;
                }
                let old_11 = i;
                i += 1;
                self.external.c.memory.set(buf.at(old_11), self.external.c.memory.get(self.external.c.FoFiType1C_getOp_nybChars.at(nyb1)));
                if i == 64 {
                    break 'repeat;
                }
                if nyb1 == 12 {
                    let old_12 = i;
                    i += 1;
                    self.external.c.memory.set(buf.at(old_12), b'-' as i8);
                }
                if !(i < 64) {
                    break;
                }
            }
            self.external.c.memory.set(buf.at(i), b'\0' as i8);
            self.external.c.memory.set(op.kind(), 2);
            let value = self.external.c.memory.atof(buf);
            self.external.c.memory.set(op.either().flt(), value);
        } else if b0 >= 32 && b0 <= 246 {
            self.external.c.memory.set(op.kind(), 1);
            self.external.c.memory.set(op.either().intgr(), b0 - 139);
        } else if b0 >= 247 && b0 <= 250 {
            self.external.c.memory.set(op.kind(), 1);
            let old_13 = pos;
            pos += 1;
            let value_2 = (b0 - 247 << 8) + self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_13, ok) + 108;
            self.external.c.memory.set(op.either().intgr(), value_2);
        } else if b0 >= 251 && b0 <= 254 {
            self.external.c.memory.set(op.kind(), 1);
            let old_14 = pos;
            pos += 1;
            let value_3 = -(b0 - 251 << 8) - self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_14, ok) - 108;
            self.external.c.memory.set(op.either().intgr(), value_3);
        } else if charstring != 0 && b0 == 255 {
            let old_15 = pos;
            pos += 1;
            x = self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_15, ok);
            let old_16 = pos;
            pos += 1;
            x = x << 8 | self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_16, ok);
            let old_17 = pos;
            pos += 1;
            x = x << 8 | self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_17, ok);
            let old_18 = pos;
            pos += 1;
            x = x << 8 | self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_18, ok);
            if x as u32 & 2147483648 != 0 {
                x = (x as u32 | 0) as i32;
            }
            self.external.c.memory.set(op.kind(), 2);
            self.external.c.memory.set(op.either().flt(), x as f64 / 65536.0);
        } else if b0 == 12 {
            self.external.c.memory.set(op.kind(), 0);
            let old_19 = pos;
            pos += 1;
            let value_4 = 3072 + self.FoFiBase_getU8(this.cast::<FoFiBase>(), old_19, ok);
            self.external.c.memory.set(op.either().op(), value_4);
        } else {
            self.external.c.memory.set(op.kind(), 0);
            self.external.c.memory.set(op.either().op(), b0);
        }
        if self.external.c.memory.get(this.nOps()) < 49 {
            let old_20 = self.external.c.memory.get(this.nOps());
            self.external.c.memory.set(this.nOps(), old_20 + 1);
            self.external.c.memory.copy(this.ops().at(old_20), op);
        }
        let result = pos;
        self.external.c.memory.leave(frame);
        result
    }

    fn Type1COp_toInt(&mut self, this: Ptr<Type1COp>) -> i32 {
        match self.external.c.memory.get(this.kind()) as i32 {
            1 => {
                return self.external.c.memory.get(this.either().intgr());
            }
            2 => {
                if self.external.c.memory.get(this.either().flt()) < -2.0E+9 || self.external.c.memory.get(this.either().flt()) > 2.0E+9 {
                    return 0;
                }
                return self.external.c.memory.get(this.either().flt()) as i32;
            }
            3 => {
                if self.external.c.memory.get(this.either().rat().den()) == 0 {
                    return 0;
                }
                return self.external.c.memory.get(this.either().rat().num()) / self.external.c.memory.get(this.either().rat().den());
            }
            _ => {
                return 0;
            }
        }
        unreachable!("C gives this no value")
    }

    fn Type1COp_toFloat(&mut self, this: Ptr<Type1COp>) -> f64 {
        match self.external.c.memory.get(this.kind()) as i32 {
            1 => {
                return self.external.c.memory.get(this.either().intgr()) as f64;
            }
            2 => {
                return self.external.c.memory.get(this.either().flt());
            }
            3 => {
                if self.external.c.memory.get(this.either().rat().den()) == 0 {
                    return 0.0;
                }
                return self.external.c.memory.get(this.either().rat().num()) as f64 / self.external.c.memory.get(this.either().rat().den()) as f64;
            }
            _ => {
                return 0.0;
            }
        }
        unreachable!("C gives this no value")
    }

    fn FoFiType1C_getDeltaIntArray(&mut self, this: Ptr<FoFiType1C>, arr: Ptr<i32>, maxLen: i32) -> i32 {
        let mut x: i32 = 0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        n = self.external.c.memory.get(this.nOps());
        if n > maxLen {
            n = maxLen;
        }
        x = 0;
        i = 0;
        while i < n {
            let value = self.Type1COp_toInt(this.ops().at(i));
            x += value;
            self.external.c.memory.set(arr.at(i), x);
            i += 1;
        }
        n
    }

    fn FoFiType1C_getDeltaFPArray(&mut self, this: Ptr<FoFiType1C>, arr: Ptr<f64>, maxLen: i32) -> i32 {
        let mut x: f64 = 0.0;
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        n = self.external.c.memory.get(this.nOps());
        if n > maxLen {
            n = maxLen;
        }
        x = 0.0;
        i = 0;
        while i < n {
            let value = self.Type1COp_toFloat(this.ops().at(i));
            x += value;
            self.external.c.memory.set(arr.at(i), x);
            i += 1;
        }
        n
    }

    fn Type1COp_isZero(&mut self, this: Ptr<Type1COp>) -> i32 {
        match self.external.c.memory.get(this.kind()) as i32 {
            1 => {
                return i32::from(self.external.c.memory.get(this.either().intgr()) == 0);
            }
            2 => {
                return i32::from(self.external.c.memory.get(this.either().flt()) == 0.0);
            }
            3 => {
                return i32::from(self.external.c.memory.get(this.either().rat().num()) == 0);
            }
            _ => {
                return 0;
            }
        }
        unreachable!("C gives this no value")
    }

    fn FoFiType1C_getString(&mut self, this: Ptr<FoFiType1C>, mut sid: i32, buf: Ptr<i8>, ok: Ptr<i32>) -> Ptr<i8> {
        let frame = self.external.c.memory.enter();
        let val = self.external.c.memory.local::<Type1CIndexVal>(1);
        let mut n: i32 = 0;
        if sid < 0 {
            self.external.c.memory.set(buf, b'\0' as i8);
        } else if sid < 391 {
            self.external.c.memory.strcpy(buf, self.external.c.memory.get(self.external.c.fofiType1CStdStrings.at(sid)));
        } else {
            sid -= 391;
            self.FoFiType1C_getIndexVal(this, this.stringIdx(), sid, val, ok);
            if self.external.c.memory.get(ok) != 0 {
                n = self.external.c.memory.get(val.len());
                if n > 255 {
                    n = 255;
                }
                self.external.c.memory.strncpy(buf, self.external.c.memory.get(this.cast::<FoFiBase>().file()).at(self.external.c.memory.get(val.pos())).cast::<i8>(), n as u64);
                self.external.c.memory.set(buf.at(n), b'\0' as i8);
            } else {
                self.external.c.memory.set(buf, b'\0' as i8);
            }
        }
        let result = buf;
        self.external.c.memory.leave(frame);
        result
    }
}
