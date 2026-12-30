//! From `JBIG2Stream`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;
use pascal_rt::run;

impl Tex {
    pub(crate) fn JBIG2Stream_reset(&mut self, this: Ptr<JBIG2Stream>) {
        let value = self.GList_new();
        self.external.c.memory.set(this.segments(), value);
        let value_2 = self.GList_new();
        self.external.c.memory.set(this.globalSegments(), value_2);
        self.external.c.memory.set(this.decoded(), 0);
    }

    pub(crate) fn JBIG2Stream_getChar(&mut self, this: Ptr<JBIG2Stream>) -> i32 {
        if self.external.c.memory.get(this.decoded()) == 0 {
            self.JBIG2Stream_decodeImage(this);
        }
        if !self.external.c.memory.get(this.dataPtr()).is_null() && self.external.c.memory.get(this.dataPtr()) < self.external.c.memory.get(this.dataEnd()) {
            let old = self.external.c.memory.get(this.dataPtr());
            self.external.c.memory.set(this.dataPtr(), old.at(1));
            return (self.external.c.memory.get(old) as i32 ^ 255) & 255;
        }
        -1
    }

    pub(crate) fn JBIG2Stream_copy(&mut self, this: Ptr<JBIG2Stream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.JBIG2Stream_new(value, this.globalsStream()).cast::<Stream>()
    }

    pub(crate) fn JBIG2Stream_drop(&mut self, this: Ptr<JBIG2Stream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 90);
        self.Stream_close_virtual(this.cast::<Stream>());
        self.Object_free(this.globalsStream());
        self.JArithmeticDecoder_delete(self.external.c.memory.get(this.arithDecoder()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.genericRegionStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.refinementRegionStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iadhStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iadwStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iaexStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iaaiStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iadtStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iaitStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iafsStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iadsStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iardxStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iardyStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iardwStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iardhStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iariStats()));
        self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iaidStats()));
        self.JBIG2HuffmanDecoder_delete(self.external.c.memory.get(this.huffDecoder()));
        self.JBIG2MMRDecoder_delete(self.external.c.memory.get(this.mmrDecoder()));
        self.Stream_delete(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn JBIG2Stream_getBlock(&mut self, this: Ptr<JBIG2Stream>, blk: Ptr<i8>, size: i32) -> i32 {
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        if self.external.c.memory.get(this.decoded()) == 0 {
            self.JBIG2Stream_decodeImage(this);
        }
        if size <= 0 {
            return 0;
        }
        if self.external.c.memory.get(this.dataEnd()).since(self.external.c.memory.get(this.dataPtr())) < size as i64 {
            n = self.external.c.memory.get(this.dataEnd()).since(self.external.c.memory.get(this.dataPtr())) as i32;
        } else {
            n = size;
        }
        i = 0;
        while i < n {
            let old = self.external.c.memory.get(this.dataPtr());
            self.external.c.memory.set(this.dataPtr(), old.at(1));
            self.external.c.memory.set(blk.at(i), (self.external.c.memory.get(old) as i32 ^ 255) as i8);
            i += 1;
        }
        n
    }

    pub(crate) fn JBIG2Stream_lookChar(&mut self, this: Ptr<JBIG2Stream>) -> i32 {
        if self.external.c.memory.get(this.decoded()) == 0 {
            self.JBIG2Stream_decodeImage(this);
        }
        if !self.external.c.memory.get(this.dataPtr()).is_null() && self.external.c.memory.get(this.dataPtr()) < self.external.c.memory.get(this.dataEnd()) {
            return (self.external.c.memory.get(self.external.c.memory.get(this.dataPtr())) as i32 ^ 255) & 255;
        }
        -1
    }

    pub(crate) fn JBIG2Stream_close(&mut self, this: Ptr<JBIG2Stream>) {
        if !self.external.c.memory.get(this.pageBitmap()).is_null() {
            self.JBIG2Bitmap_delete(self.external.c.memory.get(this.pageBitmap()));
            self.external.c.memory.set(this.pageBitmap(), Ptr::null());
        }
        if !self.external.c.memory.get(this.segments()).is_null() {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.segments());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value = self.GList_get(_list, _i).cast::<JBIG2Segment>();
                        self.JBIG2Segment_delete(value);
                        _i += 1;
                    }
                    self.GList_delete(_list);
                }
                if !false {
                    break;
                }
            }
            self.external.c.memory.set(this.segments(), Ptr::null());
        }
        if !self.external.c.memory.get(this.globalSegments()).is_null() {
            loop {
                let _list: Ptr<GList> = self.external.c.memory.get(this.globalSegments());
                {
                    let mut _i: i32 = 0;
                    _i = 0;
                    while _i < self.GList_getLength(_list) {
                        let value_2 = self.GList_get(_list, _i).cast::<JBIG2Segment>();
                        self.JBIG2Segment_delete(value_2);
                        _i += 1;
                    }
                    self.GList_delete(_list);
                }
                if !false {
                    break;
                }
            }
            self.external.c.memory.set(this.globalSegments(), Ptr::null());
        }
        let value_3 = Ptr::null();
        self.external.c.memory.set(this.dataEnd(), value_3);
        self.external.c.memory.set(this.dataPtr(), value_3);
        self.FilterStream_close(this.cast::<FilterStream>());
    }

    pub(crate) fn JBIG2Stream_new(&mut self, strA: Ptr<Stream>, globalsStreamA: Ptr<Object>) -> Ptr<JBIG2Stream> {
        let made: Ptr<JBIG2Stream> = self.external.c.memory.malloc(272).cast::<JBIG2Stream>();
        self.JBIG2Stream_init(made, strA, globalsStreamA);
        made
    }

    fn JBIG2Stream_decodeImage(&mut self, this: Ptr<JBIG2Stream>) {
        let mut t: Ptr<GList> = Ptr::null();
        if self.Object_isStream(this.globalsStream()) != 0 {
            let value = self.Object_getStream(this.globalsStream());
            self.external.c.memory.set(this.curStr(), value);
            self.Stream_reset_virtual(self.external.c.memory.get(this.curStr()));
            self.JArithmeticDecoder_setStream(self.external.c.memory.get(this.arithDecoder()), self.external.c.memory.get(this.curStr()));
            self.JBIG2HuffmanDecoder_setStream(self.external.c.memory.get(this.huffDecoder()), self.external.c.memory.get(this.curStr()));
            self.JBIG2MMRDecoder_setStream(self.external.c.memory.get(this.mmrDecoder()), self.external.c.memory.get(this.curStr()));
            self.JBIG2Stream_readSegments(this);
            self.Stream_close_virtual(self.external.c.memory.get(this.curStr()));
            t = self.external.c.memory.get(this.segments());
            self.external.c.memory.set(this.segments(), self.external.c.memory.get(this.globalSegments()));
            self.external.c.memory.set(this.globalSegments(), t);
        }
        self.external.c.memory.set(this.curStr(), self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.Stream_reset_virtual(self.external.c.memory.get(this.curStr()));
        self.JArithmeticDecoder_setStream(self.external.c.memory.get(this.arithDecoder()), self.external.c.memory.get(this.curStr()));
        self.JBIG2HuffmanDecoder_setStream(self.external.c.memory.get(this.huffDecoder()), self.external.c.memory.get(this.curStr()));
        self.JBIG2MMRDecoder_setStream(self.external.c.memory.get(this.mmrDecoder()), self.external.c.memory.get(this.curStr()));
        self.JBIG2Stream_readSegments(this);
        if !self.external.c.memory.get(this.pageBitmap()).is_null() {
            let value_2 = self.JBIG2Bitmap_getDataPtr(self.external.c.memory.get(this.pageBitmap()));
            self.external.c.memory.set(this.dataPtr(), value_2);
            let value_3 = self.JBIG2Bitmap_getDataSize(self.external.c.memory.get(this.pageBitmap()));
            self.external.c.memory.set(this.dataEnd(), self.external.c.memory.get(this.dataPtr()).at(value_3));
        } else {
            let value_4 = Ptr::null();
            self.external.c.memory.set(this.dataEnd(), value_4);
            self.external.c.memory.set(this.dataPtr(), value_4);
        }
        self.external.c.memory.set(this.decoded(), 1);
    }

    fn JBIG2HuffmanDecoder_delete(&mut self, object: Ptr<JBIG2HuffmanDecoder>) {
        if !object.is_null() {
            self.JBIG2HuffmanDecoder_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn JBIG2MMRDecoder_delete(&mut self, object: Ptr<JBIG2MMRDecoder>) {
        if !object.is_null() {
            self.JBIG2MMRDecoder_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn JBIG2Bitmap_delete(&mut self, object: Ptr<JBIG2Bitmap>) {
        if !object.is_null() {
            self.JBIG2Segment_drop_virtual(object.cast::<JBIG2Segment>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn JBIG2Segment_delete(&mut self, object: Ptr<JBIG2Segment>) {
        if !object.is_null() {
            self.JBIG2Segment_drop_virtual(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn JBIG2Stream_init(&mut self, this: Ptr<JBIG2Stream>, strA: Ptr<Stream>, globalsStreamA: Ptr<Object>) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 90);
        self.Object_init(this.globalsStream());
        self.external.c.memory.set(this.decoded(), 0);
        self.external.c.memory.set(this.pageBitmap(), Ptr::null());
        let value = self.JArithmeticDecoder_new();
        self.external.c.memory.set(this.arithDecoder(), value);
        let value_2 = self.JArithmeticDecoderStats_new(2);
        self.external.c.memory.set(this.genericRegionStats(), value_2);
        let value_3 = self.JArithmeticDecoderStats_new(2);
        self.external.c.memory.set(this.refinementRegionStats(), value_3);
        let value_4 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iadhStats(), value_4);
        let value_5 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iadwStats(), value_5);
        let value_6 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iaexStats(), value_6);
        let value_7 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iaaiStats(), value_7);
        let value_8 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iadtStats(), value_8);
        let value_9 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iaitStats(), value_9);
        let value_10 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iafsStats(), value_10);
        let value_11 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iadsStats(), value_11);
        let value_12 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iardxStats(), value_12);
        let value_13 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iardyStats(), value_13);
        let value_14 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iardwStats(), value_14);
        let value_15 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iardhStats(), value_15);
        let value_16 = self.JArithmeticDecoderStats_new(512);
        self.external.c.memory.set(this.iariStats(), value_16);
        let value_17 = self.JArithmeticDecoderStats_new(2);
        self.external.c.memory.set(this.iaidStats(), value_17);
        let value_18 = self.JBIG2HuffmanDecoder_new();
        self.external.c.memory.set(this.huffDecoder(), value_18);
        let value_19 = self.JBIG2MMRDecoder_new();
        self.external.c.memory.set(this.mmrDecoder(), value_19);
        self.Object_copy(globalsStreamA, this.globalsStream());
        let value_20 = Ptr::null();
        self.external.c.memory.set(this.globalSegments(), value_20);
        self.external.c.memory.set(this.segments(), value_20);
        self.external.c.memory.set(this.curStr(), Ptr::null());
        let value_21 = Ptr::null();
        self.external.c.memory.set(this.dataEnd(), value_21);
        self.external.c.memory.set(this.dataPtr(), value_21);
    }

    fn JBIG2HuffmanDecoder_setStream(&mut self, this: Ptr<JBIG2HuffmanDecoder>, strA: Ptr<Stream>) {
        self.external.c.memory.set(this.str(), strA);
    }

    fn JBIG2MMRDecoder_setStream(&mut self, this: Ptr<JBIG2MMRDecoder>, strA: Ptr<Stream>) {
        self.external.c.memory.set(this.str(), strA);
    }

    fn JBIG2Stream_readSegments(&mut self, this: Ptr<JBIG2Stream>) {
        let frame = self.external.c.memory.enter();
        let segNum = self.external.c.memory.local::<u32>(1);
        let segFlags = self.external.c.memory.local::<u32>(1);
        let page = self.external.c.memory.local::<u32>(1);
        let segLength = self.external.c.memory.local::<u32>(1);
        let refFlags = self.external.c.memory.local::<u32>(1);
        let mut segType: u32 = 0;
        let mut nRefSegs: u32 = 0;
        let mut refSegs: Ptr<u32> = Ptr::null();
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        let mut c3: i32 = 0;
        let mut i: u32 = 0;
        self.external.c.memory.set(this.done(), 0);
        'eoferror1: {
            'eoferror2: {
                'syntaxerror: {
                    while self.external.c.memory.get(this.done()) == 0 && self.JBIG2Stream_readULong(this, segNum) != 0 {
                        if self.JBIG2Stream_readUByte(this, segFlags) == 0 {
                            break 'eoferror1;
                        }
                        segType = self.external.c.memory.get(segFlags) & 63;
                        if self.JBIG2Stream_readUByte(this, refFlags) == 0 {
                            break 'eoferror1;
                        }
                        nRefSegs = self.external.c.memory.get(refFlags) >> 5;
                        if nRefSegs == 7 {
                            c1 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
                            if c1 == -1 || {
                                c2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
                                c2 == -1
                            } || {
                                c3 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
                                c3 == -1
                            } {
                                break 'eoferror1;
                            }
                            self.external.c.memory.set(refFlags, self.external.c.memory.get(refFlags) << 24 | (c1 << 16) as u32 | (c2 << 8) as u32 | c3 as u32);
                            nRefSegs = self.external.c.memory.get(refFlags) & 536870911;
                            i = nRefSegs.wrapping_add(9) >> 3;
                            if self.Stream_discardChars_virtual(self.external.c.memory.get(this.curStr()), i) != i {
                                break 'eoferror1;
                            }
                        }
                        refSegs = self.gmallocn(nRefSegs as i32, 4).cast::<u32>();
                        if self.external.c.memory.get(segNum) <= 256 {
                            i = 0;
                            while i < nRefSegs {
                                if self.JBIG2Stream_readUByte(this, refSegs.at(i)) == 0 {
                                    break 'eoferror2;
                                }
                                i = i.wrapping_add(1);
                            }
                        } else if self.external.c.memory.get(segNum) <= 65536 {
                            i = 0;
                            while i < nRefSegs {
                                if self.JBIG2Stream_readUWord(this, refSegs.at(i)) == 0 {
                                    break 'eoferror2;
                                }
                                i = i.wrapping_add(1);
                            }
                        } else {
                            i = 0;
                            while i < nRefSegs {
                                if self.JBIG2Stream_readULong(this, refSegs.at(i)) == 0 {
                                    break 'eoferror2;
                                }
                                i = i.wrapping_add(1);
                            }
                        }
                        if self.external.c.memory.get(segFlags) & 64 != 0 {
                            if self.JBIG2Stream_readULong(this, page) == 0 {
                                break 'eoferror2;
                            }
                        } else if self.JBIG2Stream_readUByte(this, page) == 0 {
                            break 'eoferror2;
                        }
                        if self.JBIG2Stream_readULong(this, segLength) == 0 {
                            break 'eoferror2;
                        }
                        if self.external.c.memory.get(this.pageBitmap()).is_null() && (segType >= 4 && segType <= 7 || segType >= 20 && segType <= 43) {
                            let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value, c!(b"First JBIG2 segment associated with a page must be a page information segment"), &[]);
                            break 'syntaxerror;
                        }
                        self.JArithmeticDecoder_resetByteCounter(self.external.c.memory.get(this.arithDecoder()));
                        self.JBIG2HuffmanDecoder_resetByteCounter(self.external.c.memory.get(this.huffDecoder()));
                        self.JBIG2MMRDecoder_resetByteCounter(self.external.c.memory.get(this.mmrDecoder()));
                        self.external.c.memory.set(this.byteCounter(), 0);
                        match segType {
                            0 => {
                                if self.JBIG2Stream_readSymbolDictSeg(this, self.external.c.memory.get(segNum), self.external.c.memory.get(segLength), refSegs, nRefSegs) == 0 {
                                    break 'syntaxerror;
                                }
                            }
                            4 => {
                                self.JBIG2Stream_readTextRegionSeg(this, self.external.c.memory.get(segNum), 0, 0, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            6 => {
                                self.JBIG2Stream_readTextRegionSeg(this, self.external.c.memory.get(segNum), 1, 0, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            7 => {
                                self.JBIG2Stream_readTextRegionSeg(this, self.external.c.memory.get(segNum), 1, 1, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            16 => {
                                self.JBIG2Stream_readPatternDictSeg(this, self.external.c.memory.get(segNum), self.external.c.memory.get(segLength));
                            }
                            20 => {
                                self.JBIG2Stream_readHalftoneRegionSeg(this, self.external.c.memory.get(segNum), 0, 0, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            22 => {
                                self.JBIG2Stream_readHalftoneRegionSeg(this, self.external.c.memory.get(segNum), 1, 0, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            23 => {
                                self.JBIG2Stream_readHalftoneRegionSeg(this, self.external.c.memory.get(segNum), 1, 1, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            36 => {
                                self.JBIG2Stream_readGenericRegionSeg(this, self.external.c.memory.get(segNum), 0, 0, self.external.c.memory.get(segLength));
                            }
                            38 => {
                                self.JBIG2Stream_readGenericRegionSeg(this, self.external.c.memory.get(segNum), 1, 0, self.external.c.memory.get(segLength));
                            }
                            39 => {
                                self.JBIG2Stream_readGenericRegionSeg(this, self.external.c.memory.get(segNum), 1, 1, self.external.c.memory.get(segLength));
                            }
                            40 => {
                                self.JBIG2Stream_readGenericRefinementRegionSeg(this, self.external.c.memory.get(segNum), 0, 0, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            42 => {
                                self.JBIG2Stream_readGenericRefinementRegionSeg(this, self.external.c.memory.get(segNum), 1, 0, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            43 => {
                                self.JBIG2Stream_readGenericRefinementRegionSeg(this, self.external.c.memory.get(segNum), 1, 1, self.external.c.memory.get(segLength), refSegs, nRefSegs);
                            }
                            48 => {
                                self.JBIG2Stream_readPageInfoSeg(this, self.external.c.memory.get(segLength));
                            }
                            50 => {
                                self.JBIG2Stream_readEndOfStripeSeg(this, self.external.c.memory.get(segLength));
                            }
                            51 => {
                                self.external.c.memory.set(this.done(), 1);
                            }
                            52 => {
                                self.JBIG2Stream_readProfilesSeg(this, self.external.c.memory.get(segLength));
                            }
                            53 => {
                                self.JBIG2Stream_readCodeTableSeg(this, self.external.c.memory.get(segNum), self.external.c.memory.get(segLength));
                            }
                            62 => {
                                self.JBIG2Stream_readExtensionSeg(this, self.external.c.memory.get(segLength));
                            }
                            _ => {
                                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_2, c!(b"Unknown segment type in JBIG2 stream"), &[]);
                                if self.Stream_discardChars_virtual(self.external.c.memory.get(this.curStr()), self.external.c.memory.get(segLength)) != self.external.c.memory.get(segLength) {
                                    break 'eoferror2;
                                }
                            }
                        }
                        if !(segType == 38 && self.external.c.memory.get(segLength) == 4294967295) {
                            let value_3 = self.JArithmeticDecoder_getByteCounter(self.external.c.memory.get(this.arithDecoder()));
                            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(value_3));
                            let value_4 = self.JBIG2HuffmanDecoder_getByteCounter(self.external.c.memory.get(this.huffDecoder()));
                            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(value_4));
                            let value_5 = self.JBIG2MMRDecoder_getByteCounter(self.external.c.memory.get(this.mmrDecoder()));
                            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(value_5));
                            if self.external.c.memory.get(this.byteCounter()) > self.external.c.memory.get(segLength) || self.external.c.memory.get(segLength).wrapping_sub(self.external.c.memory.get(this.byteCounter())) > 65536 {
                                let value_6 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_6, c!(b"Invalid segment length in JBIG2 stream"), &[]);
                                self.gfree(refSegs.cast::<Void>());
                                break;
                            }
                            let value_7 = self.Stream_discardChars_virtual(self.external.c.memory.get(this.curStr()), self.external.c.memory.get(segLength).wrapping_sub(self.external.c.memory.get(this.byteCounter())));
                            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(value_7));
                        }
                        self.gfree(refSegs.cast::<Void>());
                    }
                    self.external.c.memory.leave(frame);
                    return;
                }
                self.gfree(refSegs.cast::<Void>());
                self.external.c.memory.leave(frame);
                return;
            }
            self.gfree(refSegs.cast::<Void>());
        }
        let value_8 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_8, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Bitmap_getDataPtr(&mut self, this: Ptr<JBIG2Bitmap>) -> Ptr<u8> {
        self.external.c.memory.get(this.data())
    }

    fn JBIG2Bitmap_getDataSize(&mut self, this: Ptr<JBIG2Bitmap>) -> i32 {
        self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())
    }

    fn JBIG2HuffmanDecoder_drop(&mut self, this: Ptr<JBIG2HuffmanDecoder>) {

    }

    fn JBIG2MMRDecoder_drop(&mut self, this: Ptr<JBIG2MMRDecoder>) {

    }

    fn JBIG2HuffmanDecoder_new(&mut self) -> Ptr<JBIG2HuffmanDecoder> {
        let made: Ptr<JBIG2HuffmanDecoder> = self.external.c.memory.malloc(24).cast::<JBIG2HuffmanDecoder>();
        self.JBIG2HuffmanDecoder_init(made);
        made
    }

    fn JBIG2MMRDecoder_new(&mut self) -> Ptr<JBIG2MMRDecoder> {
        let made: Ptr<JBIG2MMRDecoder> = self.external.c.memory.malloc(24).cast::<JBIG2MMRDecoder>();
        self.JBIG2MMRDecoder_init(made);
        made
    }

    fn JBIG2Stream_readULong(&mut self, this: Ptr<JBIG2Stream>, x: Ptr<u32>) -> i32 {
        let mut c0: i32 = 0;
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        let mut c3: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
        if c0 == -1 || {
            c1 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
            c1 == -1
        } || {
            c2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
            c2 == -1
        } || {
            c3 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
            c3 == -1
        } {
            return 0;
        }
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(4));
        self.external.c.memory.set(x, (c0 << 24 | c1 << 16 | c2 << 8 | c3) as u32);
        1
    }

    fn JBIG2Stream_readUByte(&mut self, this: Ptr<JBIG2Stream>, x: Ptr<u32>) -> i32 {
        let mut c0: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
        if c0 == -1 {
            return 0;
        }
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
        self.external.c.memory.set(x, c0 as u32);
        1
    }

    fn JBIG2Stream_readUWord(&mut self, this: Ptr<JBIG2Stream>, x: Ptr<u32>) -> i32 {
        let mut c0: i32 = 0;
        let mut c1: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
        if c0 == -1 || {
            c1 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
            c1 == -1
        } {
            return 0;
        }
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(2));
        self.external.c.memory.set(x, (c0 << 8 | c1) as u32);
        1
    }

    fn JBIG2HuffmanDecoder_resetByteCounter(&mut self, this: Ptr<JBIG2HuffmanDecoder>) {
        self.external.c.memory.set(this.byteCounter(), 0);
    }

    fn JBIG2MMRDecoder_resetByteCounter(&mut self, this: Ptr<JBIG2MMRDecoder>) {
        self.external.c.memory.set(this.byteCounter(), 0);
    }

    fn JBIG2Stream_readSymbolDictSeg(&mut self, this: Ptr<JBIG2Stream>, segNum: u32, length: u32, refSegs: Ptr<u32>, nRefSegs: u32) -> i32 {
        let frame = self.external.c.memory.enter();
        let flags = self.external.c.memory.local::<u32>(1);
        let sdATX = self.external.c.memory.local::<i32>(4);
        let sdATY = self.external.c.memory.local::<i32>(4);
        let sdrATX = self.external.c.memory.local::<i32>(2);
        let sdrATY = self.external.c.memory.local::<i32>(2);
        let numExSyms = self.external.c.memory.local::<u32>(1);
        let numNewSyms = self.external.c.memory.local::<u32>(1);
        let dh = self.external.c.memory.local::<i32>(1);
        let dw = self.external.c.memory.local::<i32>(1);
        let refAggNum = self.external.c.memory.local::<i32>(1);
        let refDX = self.external.c.memory.local::<i32>(1);
        let refDY = self.external.c.memory.local::<i32>(1);
        let bmSize = self.external.c.memory.local::<i32>(1);
        let run = self.external.c.memory.local::<i32>(1);
        let mut symbolDict: Ptr<JBIG2SymbolDict> = Ptr::null();
        let mut huffDHTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffDWTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffBMSizeTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffAggInstTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut seg: Ptr<JBIG2Segment> = Ptr::null();
        let mut codeTables: Ptr<GList> = Ptr::null();
        let mut inputSymbolDict: Ptr<JBIG2SymbolDict> = Ptr::null();
        let mut sdTemplate: u32 = 0;
        let mut sdrTemplate: u32 = 0;
        let mut huff: u32 = 0;
        let mut refAgg: u32 = 0;
        let mut huffDH: u32 = 0;
        let mut huffDW: u32 = 0;
        let mut huffBMSize: u32 = 0;
        let mut huffAggInst: u32 = 0;
        let mut contextUsed: u32 = 0;
        let mut contextRetained: u32 = 0;
        let mut numInputSyms: u32 = 0;
        let mut symCodeLen: u32 = 0;
        let mut bitmaps: Ptr<Ptr<JBIG2Bitmap>> = Ptr::null();
        let mut collBitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut refBitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut symWidths: Ptr<u32> = Ptr::null();
        let mut symHeight: u32 = 0;
        let mut symWidth: u32 = 0;
        let mut totalWidth: u32 = 0;
        let mut x: u32 = 0;
        let mut symID: u32 = 0;
        let mut ex: i32 = 0;
        let mut prevRun: i32 = 0;
        let mut cnt: i32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut k: u32 = 0;
        symWidths = Ptr::null();
        'eoferror: {
            if self.JBIG2Stream_readUWord(this, flags) == 0 {
                break 'eoferror;
            }
            sdTemplate = self.external.c.memory.get(flags) >> 10 & 3;
            sdrTemplate = self.external.c.memory.get(flags) >> 12 & 1;
            huff = self.external.c.memory.get(flags) & 1;
            refAgg = self.external.c.memory.get(flags) >> 1 & 1;
            huffDH = self.external.c.memory.get(flags) >> 2 & 3;
            huffDW = self.external.c.memory.get(flags) >> 4 & 3;
            huffBMSize = self.external.c.memory.get(flags) >> 6 & 1;
            huffAggInst = self.external.c.memory.get(flags) >> 7 & 1;
            contextUsed = self.external.c.memory.get(flags) >> 8 & 1;
            contextRetained = self.external.c.memory.get(flags) >> 9 & 1;
            if huff == 0 {
                if sdTemplate == 0 {
                    if self.JBIG2Stream_readByte(this, sdATX) == 0 || self.JBIG2Stream_readByte(this, sdATY) == 0 || self.JBIG2Stream_readByte(this, sdATX.at(1)) == 0 || self.JBIG2Stream_readByte(this, sdATY.at(1)) == 0 || self.JBIG2Stream_readByte(this, sdATX.at(2)) == 0 || self.JBIG2Stream_readByte(this, sdATY.at(2)) == 0 || self.JBIG2Stream_readByte(this, sdATX.at(3)) == 0 || self.JBIG2Stream_readByte(this, sdATY.at(3)) == 0 {
                        break 'eoferror;
                    }
                } else if self.JBIG2Stream_readByte(this, sdATX) == 0 || self.JBIG2Stream_readByte(this, sdATY) == 0 {
                    break 'eoferror;
                }
            }
            if refAgg != 0 && sdrTemplate == 0 {
                if self.JBIG2Stream_readByte(this, sdrATX) == 0 || self.JBIG2Stream_readByte(this, sdrATY) == 0 || self.JBIG2Stream_readByte(this, sdrATX.at(1)) == 0 || self.JBIG2Stream_readByte(this, sdrATY.at(1)) == 0 {
                    break 'eoferror;
                }
            }
            if self.JBIG2Stream_readULong(this, numExSyms) == 0 || self.JBIG2Stream_readULong(this, numNewSyms) == 0 {
                break 'eoferror;
            }
            codeTables = self.GList_new();
            numInputSyms = 0;
            i = 0;
            while i < nRefSegs {
                seg = self.JBIG2Stream_findSegment(this, self.external.c.memory.get(refSegs.at(i)));
                if !seg.is_null() {
                    if self.JBIG2Segment_getType_virtual(seg) as i32 == 1 {
                        j = self.JBIG2SymbolDict_getSize(seg.cast::<JBIG2SymbolDict>());
                        if j > 2147483647 || numInputSyms > 2147483647_u32.wrapping_sub(j) {
                            let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value, c!(b"Too many input symbols in JBIG2 symbol dictionary"), &[]);
                            self.GList_delete(codeTables);
                            break 'eoferror;
                        }
                        numInputSyms = numInputSyms.wrapping_add(j);
                    } else if self.JBIG2Segment_getType_virtual(seg) as i32 == 3 {
                        self.GList_append(codeTables, seg.cast::<Void>());
                    }
                }
                i = i.wrapping_add(1);
            }
            if self.external.c.memory.get(numNewSyms) > 2147483647 || numInputSyms > 2147483647_u32.wrapping_sub(self.external.c.memory.get(numNewSyms)) {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Too many input symbols in JBIG2 symbol dictionary"), &[]);
                self.GList_delete(codeTables);
                break 'eoferror;
            }
            i = numInputSyms.wrapping_add(self.external.c.memory.get(numNewSyms));
            if i <= 1 {
                symCodeLen = (if huff != 0 { 1 } else { 0 }) as u32;
            } else {
                i = i.wrapping_sub(1);
                symCodeLen = 0;
                while i > 0 {
                    symCodeLen = symCodeLen.wrapping_add(1);
                    i >>= 1;
                }
            }
            bitmaps = self.gmallocn(numInputSyms.wrapping_add(self.external.c.memory.get(numNewSyms)) as i32, 8).cast::<Ptr<JBIG2Bitmap>>();
            i = 0;
            while i < numInputSyms.wrapping_add(self.external.c.memory.get(numNewSyms)) {
                self.external.c.memory.set(bitmaps.at(i), Ptr::null());
                i = i.wrapping_add(1);
            }
            k = 0;
            inputSymbolDict = Ptr::null();
            i = 0;
            while i < nRefSegs {
                seg = self.JBIG2Stream_findSegment(this, self.external.c.memory.get(refSegs.at(i)));
                if !seg.is_null() {
                    if self.JBIG2Segment_getType_virtual(seg) as i32 == 1 {
                        inputSymbolDict = seg.cast::<JBIG2SymbolDict>();
                        j = 0;
                        while j < self.JBIG2SymbolDict_getSize(inputSymbolDict) {
                            let old = k;
                            k = old.wrapping_add(1);
                            let value_3 = self.JBIG2SymbolDict_getBitmap(inputSymbolDict, j);
                            self.external.c.memory.set(bitmaps.at(old), value_3);
                            j = j.wrapping_add(1);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
            huffDWTable = Ptr::null();
            huffDHTable = huffDWTable;
            huffAggInstTable = Ptr::null();
            huffBMSizeTable = huffAggInstTable;
            i = 0;
            'syntaxerror: {
                'codetableerror: {
                    if huff != 0 {
                        if huffDH == 0 {
                            huffDHTable = self.external.c.huffTableD;
                        } else if huffDH == 1 {
                            huffDHTable = self.external.c.huffTableE;
                        } else {
                            if i >= self.GList_getLength(codeTables) as u32 {
                                break 'codetableerror;
                            }
                            let old_2 = i;
                            i = old_2.wrapping_add(1);
                            let value_4 = self.GList_get(codeTables, old_2 as i32).cast::<JBIG2CodeTable>();
                            huffDHTable = self.JBIG2CodeTable_getHuffTable(value_4);
                        }
                        if huffDW == 0 {
                            huffDWTable = self.external.c.huffTableB;
                        } else if huffDW == 1 {
                            huffDWTable = self.external.c.huffTableC;
                        } else {
                            if i >= self.GList_getLength(codeTables) as u32 {
                                break 'codetableerror;
                            }
                            let old_3 = i;
                            i = old_3.wrapping_add(1);
                            let value_5 = self.GList_get(codeTables, old_3 as i32).cast::<JBIG2CodeTable>();
                            huffDWTable = self.JBIG2CodeTable_getHuffTable(value_5);
                        }
                        if huffBMSize == 0 {
                            huffBMSizeTable = self.external.c.huffTableA;
                        } else {
                            if i >= self.GList_getLength(codeTables) as u32 {
                                break 'codetableerror;
                            }
                            let old_4 = i;
                            i = old_4.wrapping_add(1);
                            let value_6 = self.GList_get(codeTables, old_4 as i32).cast::<JBIG2CodeTable>();
                            huffBMSizeTable = self.JBIG2CodeTable_getHuffTable(value_6);
                        }
                        if huffAggInst == 0 {
                            huffAggInstTable = self.external.c.huffTableA;
                        } else {
                            if i >= self.GList_getLength(codeTables) as u32 {
                                break 'codetableerror;
                            }
                            let old_5 = i;
                            i = old_5.wrapping_add(1);
                            let value_7 = self.GList_get(codeTables, old_5 as i32).cast::<JBIG2CodeTable>();
                            huffAggInstTable = self.JBIG2CodeTable_getHuffTable(value_7);
                        }
                    }
                    self.GList_delete(codeTables);
                    if huff != 0 {
                        self.JBIG2HuffmanDecoder_reset(self.external.c.memory.get(this.huffDecoder()));
                    } else {
                        if contextUsed != 0 && !inputSymbolDict.is_null() {
                            let value_8 = self.JBIG2SymbolDict_getGenericRegionStats(inputSymbolDict);
                            self.JBIG2Stream_resetGenericStats(this, sdTemplate, value_8);
                        } else {
                            self.JBIG2Stream_resetGenericStats(this, sdTemplate, Ptr::null());
                        }
                        self.JBIG2Stream_resetIntStats(this, symCodeLen as i32);
                        self.JArithmeticDecoder_start(self.external.c.memory.get(this.arithDecoder()));
                    }
                    if refAgg != 0 {
                        if contextUsed != 0 && !inputSymbolDict.is_null() {
                            let value_9 = self.JBIG2SymbolDict_getRefinementRegionStats(inputSymbolDict);
                            self.JBIG2Stream_resetRefinementStats(this, sdrTemplate, value_9);
                        } else {
                            self.JBIG2Stream_resetRefinementStats(this, sdrTemplate, Ptr::null());
                        }
                    }
                    if huff != 0 && refAgg == 0 {
                        symWidths = self.gmallocn(self.external.c.memory.get(numNewSyms) as i32, 4).cast::<u32>();
                    }
                    symHeight = 0;
                    i = 0;
                    while i < self.external.c.memory.get(numNewSyms) {
                        if huff != 0 {
                            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), dh, huffDHTable);
                        } else {
                            self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), dh, self.external.c.memory.get(this.iadhStats()));
                        }
                        if self.external.c.memory.get(dh) <= 0 && -self.external.c.memory.get(dh) as u32 >= symHeight || self.external.c.memory.get(dh) > 0 && self.external.c.memory.get(dh) as u32 > 4294967295_u32.wrapping_sub(symHeight) {
                            let value_10 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_10, c!(b"Bad delta-height value in JBIG2 symbol dictionary"), &[]);
                            break 'syntaxerror;
                        }
                        symHeight = symHeight.wrapping_add(self.external.c.memory.get(dh) as u32);
                        symWidth = 0;
                        totalWidth = 0;
                        j = i;
                        if symHeight > 100000 {
                            let value_11 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_11, c!(b"Bogus symbol height value in JBIG2 symbol dictionary"), &[]);
                            break 'syntaxerror;
                        }
                        while true {
                            if huff != 0 {
                                if self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), dw, huffDWTable) == 0 {
                                    break;
                                }
                            } else if self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), dw, self.external.c.memory.get(this.iadwStats())) == 0 {
                                break;
                            }
                            if self.external.c.memory.get(dw) <= 0 && -self.external.c.memory.get(dw) as u32 >= symWidth || self.external.c.memory.get(dw) > 0 && self.external.c.memory.get(dw) as u32 > 4294967295_u32.wrapping_sub(symWidth) {
                                let value_12 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_12, c!(b"Bad delta-height value in JBIG2 symbol dictionary"), &[]);
                                break 'syntaxerror;
                            }
                            symWidth = symWidth.wrapping_add(self.external.c.memory.get(dw) as u32);
                            if i >= self.external.c.memory.get(numNewSyms) {
                                let value_13 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_13, c!(b"Too many symbols in JBIG2 symbol dictionary"), &[]);
                                break 'syntaxerror;
                            }
                            if symWidth > 100000 {
                                let value_14 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_14, c!(b"Bogus symbol width value in JBIG2 symbol dictionary"), &[]);
                                break 'syntaxerror;
                            }
                            if huff != 0 && refAgg == 0 {
                                self.external.c.memory.set(symWidths.at(i), symWidth);
                                totalWidth = totalWidth.wrapping_add(symWidth);
                            } else if refAgg != 0 {
                                if huff != 0 {
                                    if self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), refAggNum, huffAggInstTable) == 0 {
                                        break;
                                    }
                                } else if self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), refAggNum, self.external.c.memory.get(this.iaaiStats())) == 0 {
                                    break;
                                }
                                if self.external.c.memory.get(refAggNum) == 1 {
                                    if huff != 0 {
                                        symID = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), symCodeLen);
                                        self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), refDX, self.external.c.huffTableO);
                                        self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), refDY, self.external.c.huffTableO);
                                        self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), bmSize, self.external.c.huffTableA);
                                        self.JBIG2HuffmanDecoder_reset(self.external.c.memory.get(this.huffDecoder()));
                                        self.JArithmeticDecoder_start(self.external.c.memory.get(this.arithDecoder()));
                                    } else {
                                        symID = self.JArithmeticDecoder_decodeIAID(self.external.c.memory.get(this.arithDecoder()), symCodeLen, self.external.c.memory.get(this.iaidStats()));
                                        self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), refDX, self.external.c.memory.get(this.iardxStats()));
                                        self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), refDY, self.external.c.memory.get(this.iardyStats()));
                                    }
                                    if symID >= numInputSyms.wrapping_add(i) {
                                        let value_15 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                        self.c_error(1, value_15, c!(b"Invalid symbol ID in JBIG2 symbol dictionary"), &[]);
                                        break 'syntaxerror;
                                    }
                                    refBitmap = self.external.c.memory.get(bitmaps.at(symID));
                                    let value_16 = self.JBIG2Stream_readGenericRefinementRegion(this, symWidth as i32, symHeight as i32, sdrTemplate as i32, 0, refBitmap, self.external.c.memory.get(refDX), self.external.c.memory.get(refDY), sdrATX, sdrATY);
                                    self.external.c.memory.set(bitmaps.at(numInputSyms.wrapping_add(i)), value_16);
                                } else {
                                    let value_17 = self.JBIG2Stream_readTextRegion(this, huff as i32, 1, symWidth as i32, symHeight as i32, self.external.c.memory.get(refAggNum) as u32, 0, numInputSyms.wrapping_add(i) as i32, Ptr::null(), symCodeLen, bitmaps, 0, 0, 0, 1, 0, self.external.c.huffTableF, self.external.c.huffTableH, self.external.c.huffTableK, self.external.c.huffTableO, self.external.c.huffTableO, self.external.c.huffTableO, self.external.c.huffTableO, self.external.c.huffTableA, sdrTemplate, sdrATX, sdrATY);
                                    self.external.c.memory.set(bitmaps.at(numInputSyms.wrapping_add(i)), value_17);
                                }
                            } else {
                                let value_18 = self.JBIG2Stream_readGenericBitmap(this, 0, symWidth as i32, symHeight as i32, sdTemplate as i32, 0, 0, Ptr::null(), sdATX, sdATY, 0);
                                self.external.c.memory.set(bitmaps.at(numInputSyms.wrapping_add(i)), value_18);
                            }
                            i = i.wrapping_add(1);
                        }
                        if huff != 0 && refAgg == 0 {
                            if totalWidth == 0 {
                                let value_19 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_19, c!(b"Invalid height class width in JBIG2 symbol dictionary"), &[]);
                                break 'syntaxerror;
                            }
                            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), bmSize, huffBMSizeTable);
                            self.JBIG2HuffmanDecoder_reset(self.external.c.memory.get(this.huffDecoder()));
                            if self.external.c.memory.get(bmSize) == 0 {
                                collBitmap = self.JBIG2Bitmap_new(0, totalWidth as i32, symHeight as i32);
                                self.external.c.memory.set(bmSize, symHeight.wrapping_mul(totalWidth.wrapping_add(7) >> 3) as i32);
                                let value_20 = self.JBIG2Bitmap_getDataPtr(collBitmap).cast::<i8>();
                                let value_21 = self.Stream_getBlock_virtual(self.external.c.memory.get(this.curStr()), value_20, self.external.c.memory.get(bmSize)) as u32;
                                self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(value_21));
                            } else {
                                collBitmap = self.JBIG2Stream_readGenericBitmap(this, 1, totalWidth as i32, symHeight as i32, 0, 0, 0, Ptr::null(), Ptr::null(), Ptr::null(), self.external.c.memory.get(bmSize));
                            }
                            x = 0;
                            while j < i {
                                let value_22 = self.JBIG2Bitmap_getSlice(collBitmap, x, 0, self.external.c.memory.get(symWidths.at(j)), symHeight);
                                self.external.c.memory.set(bitmaps.at(numInputSyms.wrapping_add(j)), value_22);
                                x = x.wrapping_add(self.external.c.memory.get(symWidths.at(j)));
                                j = j.wrapping_add(1);
                            }
                            self.JBIG2Bitmap_delete(collBitmap);
                        }
                    }
                    symbolDict = self.JBIG2SymbolDict_new(segNum, self.external.c.memory.get(numExSyms));
                    j = 0;
                    i = j;
                    ex = 0;
                    prevRun = 1;
                    while i < numInputSyms.wrapping_add(self.external.c.memory.get(numNewSyms)) {
                        if huff != 0 {
                            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), run, self.external.c.huffTableA);
                        } else {
                            self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), run, self.external.c.memory.get(this.iaexStats()));
                        }
                        if self.external.c.memory.get(run) == 0 && prevRun == 0 {
                            let value_23 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_23, c!(b"Invalid exported symbol list in JBIG2 symbol dictionary"), &[]);
                            self.JBIG2SymbolDict_delete(symbolDict);
                            break 'syntaxerror;
                        }
                        if i.wrapping_add(self.external.c.memory.get(run) as u32) > numInputSyms.wrapping_add(self.external.c.memory.get(numNewSyms)) || ex != 0 && j.wrapping_add(self.external.c.memory.get(run) as u32) > self.external.c.memory.get(numExSyms) {
                            let value_24 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_24, c!(b"Too many exported symbols in JBIG2 symbol dictionary"), &[]);
                            self.JBIG2SymbolDict_delete(symbolDict);
                            break 'syntaxerror;
                        }
                        if ex != 0 {
                            cnt = 0;
                            while cnt < self.external.c.memory.get(run) {
                                let old_6 = j;
                                j = old_6.wrapping_add(1);
                                let old_7 = i;
                                i = old_7.wrapping_add(1);
                                let value_25 = self.JBIG2Bitmap_copy(self.external.c.memory.get(bitmaps.at(old_7)));
                                self.JBIG2SymbolDict_setBitmap(symbolDict, old_6, value_25);
                                cnt += 1;
                            }
                        } else {
                            i = i.wrapping_add(self.external.c.memory.get(run) as u32);
                        }
                        ex = i32::from(ex == 0);
                        prevRun = self.external.c.memory.get(run);
                    }
                    if j != self.external.c.memory.get(numExSyms) {
                        let value_26 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_26, c!(b"Too few symbols in JBIG2 symbol dictionary"), &[]);
                        self.JBIG2SymbolDict_delete(symbolDict);
                        break 'syntaxerror;
                    }
                    i = 0;
                    while i < self.external.c.memory.get(numNewSyms) {
                        self.JBIG2Bitmap_delete(self.external.c.memory.get(bitmaps.at(numInputSyms.wrapping_add(i))));
                        i = i.wrapping_add(1);
                    }
                    self.gfree(bitmaps.cast::<Void>());
                    if !symWidths.is_null() {
                        self.gfree(symWidths.cast::<Void>());
                    }
                    if huff == 0 && contextRetained != 0 {
                        let value_27 = self.JArithmeticDecoderStats_copy(self.external.c.memory.get(this.genericRegionStats()));
                        self.JBIG2SymbolDict_setGenericRegionStats(symbolDict, value_27);
                        if refAgg != 0 {
                            let value_28 = self.JArithmeticDecoderStats_copy(self.external.c.memory.get(this.refinementRegionStats()));
                            self.JBIG2SymbolDict_setRefinementRegionStats(symbolDict, value_28);
                        }
                    }
                    self.GList_append(self.external.c.memory.get(this.segments()), symbolDict.cast::<Void>());
                    self.external.c.memory.leave(frame);
                    return 1;
                }
                let value_29 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_29, c!(b"Missing code table in JBIG2 symbol dictionary"), &[]);
                self.GList_delete(codeTables);
            }
            i = 0;
            while i < self.external.c.memory.get(numNewSyms) {
                if !self.external.c.memory.get(bitmaps.at(numInputSyms.wrapping_add(i))).is_null() {
                    self.JBIG2Bitmap_delete(self.external.c.memory.get(bitmaps.at(numInputSyms.wrapping_add(i))));
                }
                i = i.wrapping_add(1);
            }
            self.gfree(bitmaps.cast::<Void>());
            if !symWidths.is_null() {
                self.gfree(symWidths.cast::<Void>());
            }
            self.external.c.memory.leave(frame);
            return 0;
        }
        let value_30 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_30, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
        0
    }

    fn JBIG2Stream_readTextRegionSeg(&mut self, this: Ptr<JBIG2Stream>, segNum: u32, imm: i32, lossless: i32, length: u32, refSegs: Ptr<u32>, nRefSegs: u32) {
        let frame = self.external.c.memory.enter();
        let runLengthTab = self.external.c.memory.local::<JBIG2HuffmanTable>(36);
        let w = self.external.c.memory.local::<u32>(1);
        let h = self.external.c.memory.local::<u32>(1);
        let x = self.external.c.memory.local::<u32>(1);
        let y = self.external.c.memory.local::<u32>(1);
        let segInfoFlags = self.external.c.memory.local::<u32>(1);
        let flags = self.external.c.memory.local::<u32>(1);
        let huffFlags = self.external.c.memory.local::<u32>(1);
        let numInstances = self.external.c.memory.local::<u32>(1);
        let atx = self.external.c.memory.local::<i32>(2);
        let aty = self.external.c.memory.local::<i32>(2);
        let j = self.external.c.memory.local::<i32>(1);
        let mut bitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut symCodeTab: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffFSTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffDSTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffDTTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffRDWTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffRDHTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffRDXTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffRDYTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut huffRSizeTable: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut seg: Ptr<JBIG2Segment> = Ptr::null();
        let mut codeTables: Ptr<GList> = Ptr::null();
        let mut symbolDict: Ptr<JBIG2SymbolDict> = Ptr::null();
        let mut syms: Ptr<Ptr<JBIG2Bitmap>> = Ptr::null();
        let mut extCombOp: u32 = 0;
        let mut huff: u32 = 0;
        let mut refine: u32 = 0;
        let mut logStrips: u32 = 0;
        let mut refCorner: u32 = 0;
        let mut transposed: u32 = 0;
        let mut combOp: u32 = 0;
        let mut defPixel: u32 = 0;
        let mut templ: u32 = 0;
        let mut sOffset: i32 = 0;
        let mut huffFS: u32 = 0;
        let mut huffDS: u32 = 0;
        let mut huffDT: u32 = 0;
        let mut huffRDW: u32 = 0;
        let mut huffRDH: u32 = 0;
        let mut huffRDX: u32 = 0;
        let mut huffRDY: u32 = 0;
        let mut huffRSize: u32 = 0;
        let mut numSyms: u32 = 0;
        let mut symCodeLen: u32 = 0;
        let mut i: u32 = 0;
        let mut k: u32 = 0;
        let mut kk: u32 = 0;
        let mut segSize: u32 = 0;
        'eoferror: {
            if self.JBIG2Stream_readULong(this, w) == 0 || self.JBIG2Stream_readULong(this, h) == 0 || self.JBIG2Stream_readULong(this, x) == 0 || self.JBIG2Stream_readULong(this, y) == 0 || self.JBIG2Stream_readUByte(this, segInfoFlags) == 0 {
                break 'eoferror;
            }
            if self.external.c.memory.get(w) == 0 || self.external.c.memory.get(h) == 0 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad size in JBIG2 text region segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            if self.external.c.memory.get(w) / 10 > self.external.c.memory.get(this.pageW()) || self.external.c.memory.get(h) / 10 > self.external.c.memory.get(this.pageH()) || self.external.c.memory.get(x) / 10 > self.external.c.memory.get(this.pageW()) || self.external.c.memory.get(y) / 10 > self.external.c.memory.get(this.pageH()) {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Bad size or position in JBIG2 text region segment"), &[]);
                self.external.c.memory.set(this.done(), 1);
                self.external.c.memory.leave(frame);
                return;
            }
            extCombOp = self.external.c.memory.get(segInfoFlags) & 7;
            if self.JBIG2Stream_readUWord(this, flags) == 0 {
                break 'eoferror;
            }
            huff = self.external.c.memory.get(flags) & 1;
            refine = self.external.c.memory.get(flags) >> 1 & 1;
            logStrips = self.external.c.memory.get(flags) >> 2 & 3;
            refCorner = self.external.c.memory.get(flags) >> 4 & 3;
            transposed = self.external.c.memory.get(flags) >> 6 & 1;
            combOp = self.external.c.memory.get(flags) >> 7 & 3;
            defPixel = self.external.c.memory.get(flags) >> 9 & 1;
            sOffset = (self.external.c.memory.get(flags) >> 10 & 31) as i32;
            if sOffset & 16 != 0 {
                sOffset |= -16;
            }
            templ = self.external.c.memory.get(flags) >> 15 & 1;
            huffDT = 0;
            huffDS = huffDT;
            huffFS = huffDS;
            huffRSize = 0;
            huffRDY = huffRSize;
            huffRDX = huffRDY;
            huffRDH = huffRDX;
            huffRDW = huffRDH;
            if huff != 0 {
                if self.JBIG2Stream_readUWord(this, huffFlags) == 0 {
                    break 'eoferror;
                }
                huffFS = self.external.c.memory.get(huffFlags) & 3;
                huffDS = self.external.c.memory.get(huffFlags) >> 2 & 3;
                huffDT = self.external.c.memory.get(huffFlags) >> 4 & 3;
                huffRDW = self.external.c.memory.get(huffFlags) >> 6 & 3;
                huffRDH = self.external.c.memory.get(huffFlags) >> 8 & 3;
                huffRDX = self.external.c.memory.get(huffFlags) >> 10 & 3;
                huffRDY = self.external.c.memory.get(huffFlags) >> 12 & 3;
                huffRSize = self.external.c.memory.get(huffFlags) >> 14 & 1;
            }
            if refine != 0 && templ == 0 {
                if self.JBIG2Stream_readByte(this, atx) == 0 || self.JBIG2Stream_readByte(this, aty) == 0 || self.JBIG2Stream_readByte(this, atx.at(1)) == 0 || self.JBIG2Stream_readByte(this, aty.at(1)) == 0 {
                    break 'eoferror;
                }
            }
            if self.JBIG2Stream_readULong(this, numInstances) == 0 {
                break 'eoferror;
            }
            codeTables = self.GList_new();
            numSyms = 0;
            i = 0;
            while i < nRefSegs {
                seg = self.JBIG2Stream_findSegment(this, self.external.c.memory.get(refSegs.at(i)));
                if !seg.is_null() {
                    if self.JBIG2Segment_getType_virtual(seg) as i32 == 1 {
                        segSize = self.JBIG2SymbolDict_getSize(seg.cast::<JBIG2SymbolDict>());
                        if segSize > 2147483647 || numSyms > 2147483647_u32.wrapping_sub(segSize) {
                            let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_3, c!(b"Too many symbols in JBIG2 text region"), &[]);
                            self.GList_delete(codeTables);
                            self.external.c.memory.leave(frame);
                            return;
                        }
                        numSyms = numSyms.wrapping_add(segSize);
                    } else if self.JBIG2Segment_getType_virtual(seg) as i32 == 3 {
                        self.GList_append(codeTables, seg.cast::<Void>());
                    }
                } else {
                    let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_4, c!(b"Invalid segment reference in JBIG2 text region"), &[]);
                    self.GList_delete(codeTables);
                    self.external.c.memory.leave(frame);
                    return;
                }
                i = i.wrapping_add(1);
            }
            i = numSyms;
            if i <= 1 {
                symCodeLen = (if huff != 0 { 1 } else { 0 }) as u32;
            } else {
                i = i.wrapping_sub(1);
                symCodeLen = 0;
                while i > 0 {
                    symCodeLen = symCodeLen.wrapping_add(1);
                    i >>= 1;
                }
            }
            syms = self.gmallocn(numSyms as i32, 8).cast::<Ptr<JBIG2Bitmap>>();
            kk = 0;
            i = 0;
            while i < nRefSegs {
                seg = self.JBIG2Stream_findSegment(this, self.external.c.memory.get(refSegs.at(i)));
                if !seg.is_null() {
                    if self.JBIG2Segment_getType_virtual(seg) as i32 == 1 {
                        symbolDict = seg.cast::<JBIG2SymbolDict>();
                        k = 0;
                        while k < self.JBIG2SymbolDict_getSize(symbolDict) {
                            let old = kk;
                            kk = old.wrapping_add(1);
                            let value_5 = self.JBIG2SymbolDict_getBitmap(symbolDict, k);
                            self.external.c.memory.set(syms.at(old), value_5);
                            k = k.wrapping_add(1);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
            huffDTTable = Ptr::null();
            huffDSTable = huffDTTable;
            huffFSTable = huffDSTable;
            huffRDHTable = Ptr::null();
            huffRDWTable = huffRDHTable;
            huffRSizeTable = Ptr::null();
            huffRDYTable = huffRSizeTable;
            huffRDXTable = huffRDYTable;
            i = 0;
            'codetableerror: {
                if huff != 0 {
                    if huffFS == 0 {
                        huffFSTable = self.external.c.huffTableF;
                    } else if huffFS == 1 {
                        huffFSTable = self.external.c.huffTableG;
                    } else {
                        if i >= self.GList_getLength(codeTables) as u32 {
                            break 'codetableerror;
                        }
                        let old_2 = i;
                        i = old_2.wrapping_add(1);
                        let value_6 = self.GList_get(codeTables, old_2 as i32).cast::<JBIG2CodeTable>();
                        huffFSTable = self.JBIG2CodeTable_getHuffTable(value_6);
                    }
                    if huffDS == 0 {
                        huffDSTable = self.external.c.huffTableH;
                    } else if huffDS == 1 {
                        huffDSTable = self.external.c.huffTableI;
                    } else if huffDS == 2 {
                        huffDSTable = self.external.c.huffTableJ;
                    } else {
                        if i >= self.GList_getLength(codeTables) as u32 {
                            break 'codetableerror;
                        }
                        let old_3 = i;
                        i = old_3.wrapping_add(1);
                        let value_7 = self.GList_get(codeTables, old_3 as i32).cast::<JBIG2CodeTable>();
                        huffDSTable = self.JBIG2CodeTable_getHuffTable(value_7);
                    }
                    if huffDT == 0 {
                        huffDTTable = self.external.c.huffTableK;
                    } else if huffDT == 1 {
                        huffDTTable = self.external.c.huffTableL;
                    } else if huffDT == 2 {
                        huffDTTable = self.external.c.huffTableM;
                    } else {
                        if i >= self.GList_getLength(codeTables) as u32 {
                            break 'codetableerror;
                        }
                        let old_4 = i;
                        i = old_4.wrapping_add(1);
                        let value_8 = self.GList_get(codeTables, old_4 as i32).cast::<JBIG2CodeTable>();
                        huffDTTable = self.JBIG2CodeTable_getHuffTable(value_8);
                    }
                    if huffRDW == 0 {
                        huffRDWTable = self.external.c.huffTableN;
                    } else if huffRDW == 1 {
                        huffRDWTable = self.external.c.huffTableO;
                    } else {
                        if i >= self.GList_getLength(codeTables) as u32 {
                            break 'codetableerror;
                        }
                        let old_5 = i;
                        i = old_5.wrapping_add(1);
                        let value_9 = self.GList_get(codeTables, old_5 as i32).cast::<JBIG2CodeTable>();
                        huffRDWTable = self.JBIG2CodeTable_getHuffTable(value_9);
                    }
                    if huffRDH == 0 {
                        huffRDHTable = self.external.c.huffTableN;
                    } else if huffRDH == 1 {
                        huffRDHTable = self.external.c.huffTableO;
                    } else {
                        if i >= self.GList_getLength(codeTables) as u32 {
                            break 'codetableerror;
                        }
                        let old_6 = i;
                        i = old_6.wrapping_add(1);
                        let value_10 = self.GList_get(codeTables, old_6 as i32).cast::<JBIG2CodeTable>();
                        huffRDHTable = self.JBIG2CodeTable_getHuffTable(value_10);
                    }
                    if huffRDX == 0 {
                        huffRDXTable = self.external.c.huffTableN;
                    } else if huffRDX == 1 {
                        huffRDXTable = self.external.c.huffTableO;
                    } else {
                        if i >= self.GList_getLength(codeTables) as u32 {
                            break 'codetableerror;
                        }
                        let old_7 = i;
                        i = old_7.wrapping_add(1);
                        let value_11 = self.GList_get(codeTables, old_7 as i32).cast::<JBIG2CodeTable>();
                        huffRDXTable = self.JBIG2CodeTable_getHuffTable(value_11);
                    }
                    if huffRDY == 0 {
                        huffRDYTable = self.external.c.huffTableN;
                    } else if huffRDY == 1 {
                        huffRDYTable = self.external.c.huffTableO;
                    } else {
                        if i >= self.GList_getLength(codeTables) as u32 {
                            break 'codetableerror;
                        }
                        let old_8 = i;
                        i = old_8.wrapping_add(1);
                        let value_12 = self.GList_get(codeTables, old_8 as i32).cast::<JBIG2CodeTable>();
                        huffRDYTable = self.JBIG2CodeTable_getHuffTable(value_12);
                    }
                    if huffRSize == 0 {
                        huffRSizeTable = self.external.c.huffTableA;
                    } else {
                        if i >= self.GList_getLength(codeTables) as u32 {
                            break 'codetableerror;
                        }
                        let old_9 = i;
                        i = old_9.wrapping_add(1);
                        let value_13 = self.GList_get(codeTables, old_9 as i32).cast::<JBIG2CodeTable>();
                        huffRSizeTable = self.JBIG2CodeTable_getHuffTable(value_13);
                    }
                }
                self.GList_delete(codeTables);
                if huff != 0 {
                    self.JBIG2HuffmanDecoder_reset(self.external.c.memory.get(this.huffDecoder()));
                    i = 0;
                    while i < 32 {
                        self.external.c.memory.set(runLengthTab.at(i).val(), i as i32);
                        let value_14 = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), 4);
                        self.external.c.memory.set(runLengthTab.at(i).prefixLen(), value_14);
                        self.external.c.memory.set(runLengthTab.at(i).rangeLen(), 0);
                        self.external.c.memory.set(runLengthTab.at(i).prefix(), 0);
                        i = i.wrapping_add(1);
                    }
                    self.external.c.memory.set(runLengthTab.at(32).val(), 259);
                    let value_15 = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), 4);
                    self.external.c.memory.set(runLengthTab.at(32).prefixLen(), value_15);
                    self.external.c.memory.set(runLengthTab.at(32).rangeLen(), 2);
                    self.external.c.memory.set(runLengthTab.at(32).prefix(), 0);
                    self.external.c.memory.set(runLengthTab.at(33).val(), 515);
                    let value_16 = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), 4);
                    self.external.c.memory.set(runLengthTab.at(33).prefixLen(), value_16);
                    self.external.c.memory.set(runLengthTab.at(33).rangeLen(), 3);
                    self.external.c.memory.set(runLengthTab.at(33).prefix(), 0);
                    self.external.c.memory.set(runLengthTab.at(34).val(), 523);
                    let value_17 = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), 4);
                    self.external.c.memory.set(runLengthTab.at(34).prefixLen(), value_17);
                    self.external.c.memory.set(runLengthTab.at(34).rangeLen(), 7);
                    self.external.c.memory.set(runLengthTab.at(34).prefix(), 0);
                    self.external.c.memory.set(runLengthTab.at(35).prefixLen(), 0);
                    self.external.c.memory.set(runLengthTab.at(35).rangeLen(), 4294967295);
                    self.external.c.memory.set(runLengthTab.at(35).prefix(), 0);
                    self.JBIG2HuffmanDecoder_buildTable(self.external.c.memory.get(this.huffDecoder()), runLengthTab, 35);
                    symCodeTab = self.gmallocn(numSyms.wrapping_add(1) as i32, 16).cast::<JBIG2HuffmanTable>();
                    i = 0;
                    while i < numSyms {
                        self.external.c.memory.set(symCodeTab.at(i).val(), i as i32);
                        self.external.c.memory.set(symCodeTab.at(i).rangeLen(), 0);
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    while i < numSyms {
                        self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), j, runLengthTab);
                        if self.external.c.memory.get(j) > 512 {
                            self.external.c.memory.set(j, self.external.c.memory.get(j) - 512);
                            while self.external.c.memory.get(j) != 0 && i < numSyms {
                                let old_10 = i;
                                i = old_10.wrapping_add(1);
                                self.external.c.memory.set(symCodeTab.at(old_10).prefixLen(), 0);
                                self.external.c.memory.set(j, self.external.c.memory.get(j) - 1);
                            }
                        } else if self.external.c.memory.get(j) > 256 {
                            if i == 0 {
                                let value_18 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_18, c!(b"Invalid code in JBIG2 text region"), &[]);
                                self.gfree(syms.cast::<Void>());
                                self.gfree(symCodeTab.cast::<Void>());
                                self.external.c.memory.leave(frame);
                                return;
                            }
                            self.external.c.memory.set(j, self.external.c.memory.get(j) - 256);
                            while self.external.c.memory.get(j) != 0 && i < numSyms {
                                self.external.c.memory.set(symCodeTab.at(i).prefixLen(), self.external.c.memory.get(symCodeTab.at(i.wrapping_sub(1)).prefixLen()));
                                i = i.wrapping_add(1);
                                self.external.c.memory.set(j, self.external.c.memory.get(j) - 1);
                            }
                        } else {
                            let old_11 = i;
                            i = old_11.wrapping_add(1);
                            self.external.c.memory.set(symCodeTab.at(old_11).prefixLen(), self.external.c.memory.get(j) as u32);
                        }
                    }
                    self.external.c.memory.set(symCodeTab.at(numSyms).prefixLen(), 0);
                    self.external.c.memory.set(symCodeTab.at(numSyms).rangeLen(), 4294967295);
                    self.JBIG2HuffmanDecoder_buildTable(self.external.c.memory.get(this.huffDecoder()), symCodeTab, numSyms);
                    self.JBIG2HuffmanDecoder_reset(self.external.c.memory.get(this.huffDecoder()));
                } else {
                    symCodeTab = Ptr::null();
                    self.JBIG2Stream_resetIntStats(this, symCodeLen as i32);
                    self.JArithmeticDecoder_start(self.external.c.memory.get(this.arithDecoder()));
                }
                if refine != 0 {
                    self.JBIG2Stream_resetRefinementStats(this, templ, Ptr::null());
                }
                bitmap = self.JBIG2Stream_readTextRegion(this, huff as i32, refine as i32, self.external.c.memory.get(w) as i32, self.external.c.memory.get(h) as i32, self.external.c.memory.get(numInstances), logStrips, numSyms as i32, symCodeTab, symCodeLen, syms, defPixel, combOp, transposed, refCorner, sOffset, huffFSTable, huffDSTable, huffDTTable, huffRDWTable, huffRDHTable, huffRDXTable, huffRDYTable, huffRSizeTable, templ, atx, aty);
                self.gfree(syms.cast::<Void>());
                if imm != 0 {
                    if self.external.c.memory.get(this.pageH()) == 4294967295 && self.external.c.memory.get(y).wrapping_add(self.external.c.memory.get(h)) > self.external.c.memory.get(this.curPageH()) {
                        self.JBIG2Bitmap_expand(self.external.c.memory.get(this.pageBitmap()), self.external.c.memory.get(y).wrapping_add(self.external.c.memory.get(h)) as i32, self.external.c.memory.get(this.pageDefPixel()));
                    }
                    self.JBIG2Bitmap_combine(self.external.c.memory.get(this.pageBitmap()), bitmap, self.external.c.memory.get(x) as i32, self.external.c.memory.get(y) as i32, extCombOp);
                    self.JBIG2Bitmap_delete(bitmap);
                } else {
                    self.JBIG2Segment_setSegNum(bitmap.cast::<JBIG2Segment>(), segNum);
                    self.GList_append(self.external.c.memory.get(this.segments()), bitmap.cast::<Void>());
                }
                if huff != 0 {
                    self.gfree(symCodeTab.cast::<Void>());
                }
                self.external.c.memory.leave(frame);
                return;
            }
            let value_19 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_19, c!(b"Missing code table in JBIG2 text region"), &[]);
            self.GList_delete(codeTables);
            self.gfree(syms.cast::<Void>());
            self.external.c.memory.leave(frame);
            return;
        }
        let value_20 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_20, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Stream_readPatternDictSeg(&mut self, this: Ptr<JBIG2Stream>, segNum: u32, length: u32) {
        let frame = self.external.c.memory.enter();
        let flags = self.external.c.memory.local::<u32>(1);
        let patternW = self.external.c.memory.local::<u32>(1);
        let patternH = self.external.c.memory.local::<u32>(1);
        let grayMax = self.external.c.memory.local::<u32>(1);
        let atx = self.external.c.memory.local::<i32>(4);
        let aty = self.external.c.memory.local::<i32>(4);
        let mut patternDict: Ptr<JBIG2PatternDict> = Ptr::null();
        let mut bitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut templ: u32 = 0;
        let mut mmr: u32 = 0;
        let mut i: u32 = 0;
        let mut x: u32 = 0;
        'eoferror: {
            if self.JBIG2Stream_readUByte(this, flags) == 0 || self.JBIG2Stream_readUByte(this, patternW) == 0 || self.JBIG2Stream_readUByte(this, patternH) == 0 || self.JBIG2Stream_readULong(this, grayMax) == 0 {
                break 'eoferror;
            }
            if self.external.c.memory.get(patternW) == 0 || self.external.c.memory.get(patternH) == 0 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad size in JBIG2 pattern dictionary segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            templ = self.external.c.memory.get(flags) >> 1 & 3;
            mmr = self.external.c.memory.get(flags) & 1;
            if mmr == 0 {
                self.JBIG2Stream_resetGenericStats(this, templ, Ptr::null());
                self.JArithmeticDecoder_start(self.external.c.memory.get(this.arithDecoder()));
            }
            self.external.c.memory.set(atx, -(self.external.c.memory.get(patternW) as i32));
            self.external.c.memory.set(aty, 0);
            self.external.c.memory.set(atx.at(1), -3);
            self.external.c.memory.set(aty.at(1), -1);
            self.external.c.memory.set(atx.at(2), 2);
            self.external.c.memory.set(aty.at(2), -2);
            self.external.c.memory.set(atx.at(3), -2);
            self.external.c.memory.set(aty.at(3), -2);
            bitmap = self.JBIG2Stream_readGenericBitmap(this, mmr as i32, self.external.c.memory.get(grayMax).wrapping_add(1).wrapping_mul(self.external.c.memory.get(patternW)) as i32, self.external.c.memory.get(patternH) as i32, templ as i32, 0, 0, Ptr::null(), atx, aty, length.wrapping_sub(7) as i32);
            patternDict = self.JBIG2PatternDict_new(segNum, self.external.c.memory.get(grayMax).wrapping_add(1));
            x = 0;
            i = 0;
            while i <= self.external.c.memory.get(grayMax) {
                let value_2 = self.JBIG2Bitmap_getSlice(bitmap, x, 0, self.external.c.memory.get(patternW), self.external.c.memory.get(patternH));
                self.JBIG2PatternDict_setBitmap(patternDict, i, value_2);
                x = x.wrapping_add(self.external.c.memory.get(patternW));
                i = i.wrapping_add(1);
            }
            self.JBIG2Bitmap_delete(bitmap);
            self.GList_append(self.external.c.memory.get(this.segments()), patternDict.cast::<Void>());
            self.external.c.memory.leave(frame);
            return;
        }
        let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_3, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Stream_readHalftoneRegionSeg(&mut self, this: Ptr<JBIG2Stream>, segNum: u32, imm: i32, lossless: i32, length: u32, refSegs: Ptr<u32>, nRefSegs: u32) {
        let frame = self.external.c.memory.enter();
        let w = self.external.c.memory.local::<u32>(1);
        let h = self.external.c.memory.local::<u32>(1);
        let x = self.external.c.memory.local::<u32>(1);
        let y = self.external.c.memory.local::<u32>(1);
        let segInfoFlags = self.external.c.memory.local::<u32>(1);
        let flags = self.external.c.memory.local::<u32>(1);
        let gridW = self.external.c.memory.local::<u32>(1);
        let gridH = self.external.c.memory.local::<u32>(1);
        let stepX = self.external.c.memory.local::<u32>(1);
        let stepY = self.external.c.memory.local::<u32>(1);
        let atx = self.external.c.memory.local::<i32>(4);
        let aty = self.external.c.memory.local::<i32>(4);
        let gridX = self.external.c.memory.local::<i32>(1);
        let gridY = self.external.c.memory.local::<i32>(1);
        let mut bitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut seg: Ptr<JBIG2Segment> = Ptr::null();
        let mut patternDict: Ptr<JBIG2PatternDict> = Ptr::null();
        let mut skipBitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut grayImg: Ptr<u32> = Ptr::null();
        let mut grayBitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut patternBitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut extCombOp: u32 = 0;
        let mut mmr: u32 = 0;
        let mut templ: u32 = 0;
        let mut enableSkip: u32 = 0;
        let mut combOp: u32 = 0;
        let mut patW: u32 = 0;
        let mut patH: u32 = 0;
        let mut xx: i32 = 0;
        let mut yy: i32 = 0;
        let mut bit: i32 = 0;
        let mut j: i32 = 0;
        let mut bpp: u32 = 0;
        let mut m: u32 = 0;
        let mut n: u32 = 0;
        let mut i: u32 = 0;
        'eoferror: {
            if self.JBIG2Stream_readULong(this, w) == 0 || self.JBIG2Stream_readULong(this, h) == 0 || self.JBIG2Stream_readULong(this, x) == 0 || self.JBIG2Stream_readULong(this, y) == 0 || self.JBIG2Stream_readUByte(this, segInfoFlags) == 0 {
                break 'eoferror;
            }
            if self.external.c.memory.get(w) / 10 > self.external.c.memory.get(this.pageW()) || self.external.c.memory.get(h) / 10 > self.external.c.memory.get(this.pageH()) || self.external.c.memory.get(x) / 10 > self.external.c.memory.get(this.pageW()) || self.external.c.memory.get(y) / 10 > self.external.c.memory.get(this.pageH()) {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad size or position in JBIG2 halftone region segment"), &[]);
                self.external.c.memory.set(this.done(), 1);
                self.external.c.memory.leave(frame);
                return;
            }
            extCombOp = self.external.c.memory.get(segInfoFlags) & 7;
            if self.JBIG2Stream_readUByte(this, flags) == 0 {
                break 'eoferror;
            }
            mmr = self.external.c.memory.get(flags) & 1;
            templ = self.external.c.memory.get(flags) >> 1 & 3;
            enableSkip = self.external.c.memory.get(flags) >> 3 & 1;
            combOp = self.external.c.memory.get(flags) >> 4 & 7;
            if self.JBIG2Stream_readULong(this, gridW) == 0 || self.JBIG2Stream_readULong(this, gridH) == 0 || self.JBIG2Stream_readLong(this, gridX) == 0 || self.JBIG2Stream_readLong(this, gridY) == 0 || self.JBIG2Stream_readUWord(this, stepX) == 0 || self.JBIG2Stream_readUWord(this, stepY) == 0 {
                break 'eoferror;
            }
            if self.external.c.memory.get(w) == 0 || self.external.c.memory.get(h) == 0 || self.external.c.memory.get(w) >= 2147483647 / self.external.c.memory.get(h) {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Bad bitmap size in JBIG2 halftone segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            if self.external.c.memory.get(gridW) == 0 || self.external.c.memory.get(gridH) == 0 || self.external.c.memory.get(gridW) >= 2147483647 / self.external.c.memory.get(gridH) {
                let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_3, c!(b"Bad grid size in JBIG2 halftone segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            if nRefSegs != 1 {
                let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_4, c!(b"Bad symbol dictionary reference in JBIG2 halftone segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            seg = self.JBIG2Stream_findSegment(this, self.external.c.memory.get(refSegs));
            if seg.is_null() || self.JBIG2Segment_getType_virtual(seg) as i32 != 2 {
                let value_5 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_5, c!(b"Bad symbol dictionary reference in JBIG2 halftone segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            patternDict = seg.cast::<JBIG2PatternDict>();
            i = self.JBIG2PatternDict_getSize(patternDict);
            if i <= 1 {
                bpp = 0;
            } else {
                i = i.wrapping_sub(1);
                bpp = 0;
                while i > 0 {
                    bpp = bpp.wrapping_add(1);
                    i >>= 1;
                }
            }
            let value_6 = self.JBIG2PatternDict_getBitmap(patternDict, 0);
            patW = self.JBIG2Bitmap_getWidth(value_6) as u32;
            let value_7 = self.JBIG2PatternDict_getBitmap(patternDict, 0);
            patH = self.JBIG2Bitmap_getHeight(value_7) as u32;
            if mmr == 0 {
                self.JBIG2Stream_resetGenericStats(this, templ, Ptr::null());
                self.JArithmeticDecoder_start(self.external.c.memory.get(this.arithDecoder()));
            }
            bitmap = self.JBIG2Bitmap_new(segNum, self.external.c.memory.get(w) as i32, self.external.c.memory.get(h) as i32);
            if self.external.c.memory.get(flags) & 128 != 0 {
                self.JBIG2Bitmap_clearToOne(bitmap);
            } else {
                self.JBIG2Bitmap_clearToZero(bitmap);
            }
            skipBitmap = Ptr::null();
            if enableSkip != 0 {
                skipBitmap = self.JBIG2Bitmap_new(0, self.external.c.memory.get(gridW) as i32, self.external.c.memory.get(gridH) as i32);
                self.JBIG2Bitmap_clearToZero(skipBitmap);
                m = 0;
                while m < self.external.c.memory.get(gridH) {
                    n = 0;
                    while n < self.external.c.memory.get(gridW) {
                        xx = (self.external.c.memory.get(gridX) as u32).wrapping_add(m.wrapping_mul(self.external.c.memory.get(stepY))).wrapping_add(n.wrapping_mul(self.external.c.memory.get(stepX))) as i32;
                        yy = (self.external.c.memory.get(gridY) as u32).wrapping_add(m.wrapping_mul(self.external.c.memory.get(stepX))).wrapping_sub(n.wrapping_mul(self.external.c.memory.get(stepY))) as i32;
                        if xx + patW as i32 >> 8 <= 0 || xx >> 8 >= self.external.c.memory.get(w) as i32 || yy + patH as i32 >> 8 <= 0 || yy >> 8 >= self.external.c.memory.get(h) as i32 {
                            self.JBIG2Bitmap_setPixel(skipBitmap, n as i32, m as i32);
                        }
                        n = n.wrapping_add(1);
                    }
                    m = m.wrapping_add(1);
                }
            }
            grayImg = self.gmallocn(self.external.c.memory.get(gridW).wrapping_mul(self.external.c.memory.get(gridH)) as i32, 4).cast::<u32>();
            self.external.c.memory.memset(grayImg.cast::<Void>(), 0, (self.external.c.memory.get(gridW).wrapping_mul(self.external.c.memory.get(gridH)) as u64).wrapping_mul(4));
            self.external.c.memory.set(atx, if templ <= 1 { 3 } else { 2 });
            self.external.c.memory.set(aty, -1);
            self.external.c.memory.set(atx.at(1), -3);
            self.external.c.memory.set(aty.at(1), -1);
            self.external.c.memory.set(atx.at(2), 2);
            self.external.c.memory.set(aty.at(2), -2);
            self.external.c.memory.set(atx.at(3), -2);
            self.external.c.memory.set(aty.at(3), -2);
            j = bpp.wrapping_sub(1) as i32;
            while j >= 0 {
                grayBitmap = self.JBIG2Stream_readGenericBitmap(this, mmr as i32, self.external.c.memory.get(gridW) as i32, self.external.c.memory.get(gridH) as i32, templ as i32, 0, enableSkip as i32, skipBitmap, atx, aty, -1);
                i = 0;
                m = 0;
                while m < self.external.c.memory.get(gridH) {
                    n = 0;
                    while n < self.external.c.memory.get(gridW) {
                        bit = (self.JBIG2Bitmap_getPixel(grayBitmap, n as i32, m as i32) as u32 ^ self.external.c.memory.get(grayImg.at(i)) & 1) as i32;
                        self.external.c.memory.set(grayImg.at(i), self.external.c.memory.get(grayImg.at(i)) << 1 | bit as u32);
                        i = i.wrapping_add(1);
                        n = n.wrapping_add(1);
                    }
                    m = m.wrapping_add(1);
                }
                self.JBIG2Bitmap_delete(grayBitmap);
                j -= 1;
            }
            i = 0;
            m = 0;
            while m < self.external.c.memory.get(gridH) {
                xx = (self.external.c.memory.get(gridX) as u32).wrapping_add(m.wrapping_mul(self.external.c.memory.get(stepY))) as i32;
                yy = (self.external.c.memory.get(gridY) as u32).wrapping_add(m.wrapping_mul(self.external.c.memory.get(stepX))) as i32;
                n = 0;
                while n < self.external.c.memory.get(gridW) {
                    if !(enableSkip != 0 && self.JBIG2Bitmap_getPixel(skipBitmap, n as i32, m as i32) != 0) {
                        patternBitmap = self.JBIG2PatternDict_getBitmap(patternDict, self.external.c.memory.get(grayImg.at(i)));
                        self.JBIG2Bitmap_combine(bitmap, patternBitmap, xx >> 8, yy >> 8, combOp);
                    }
                    xx = (xx as u32).wrapping_add(self.external.c.memory.get(stepX)) as i32;
                    yy = (yy as u32).wrapping_sub(self.external.c.memory.get(stepY)) as i32;
                    i = i.wrapping_add(1);
                    n = n.wrapping_add(1);
                }
                m = m.wrapping_add(1);
            }
            self.gfree(grayImg.cast::<Void>());
            if !skipBitmap.is_null() {
                self.JBIG2Bitmap_delete(skipBitmap);
            }
            if imm != 0 {
                if self.external.c.memory.get(this.pageH()) == 4294967295 && self.external.c.memory.get(y).wrapping_add(self.external.c.memory.get(h)) > self.external.c.memory.get(this.curPageH()) {
                    self.JBIG2Bitmap_expand(self.external.c.memory.get(this.pageBitmap()), self.external.c.memory.get(y).wrapping_add(self.external.c.memory.get(h)) as i32, self.external.c.memory.get(this.pageDefPixel()));
                }
                self.JBIG2Bitmap_combine(self.external.c.memory.get(this.pageBitmap()), bitmap, self.external.c.memory.get(x) as i32, self.external.c.memory.get(y) as i32, extCombOp);
                self.JBIG2Bitmap_delete(bitmap);
            } else {
                self.GList_append(self.external.c.memory.get(this.segments()), bitmap.cast::<Void>());
            }
            self.external.c.memory.leave(frame);
            return;
        }
        let value_8 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_8, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Stream_readGenericRegionSeg(&mut self, this: Ptr<JBIG2Stream>, segNum: u32, imm: i32, lossless: i32, length: u32) {
        let frame = self.external.c.memory.enter();
        let w = self.external.c.memory.local::<u32>(1);
        let h = self.external.c.memory.local::<u32>(1);
        let x = self.external.c.memory.local::<u32>(1);
        let y = self.external.c.memory.local::<u32>(1);
        let segInfoFlags = self.external.c.memory.local::<u32>(1);
        let rowCount = self.external.c.memory.local::<u32>(1);
        let flags = self.external.c.memory.local::<u32>(1);
        let atx = self.external.c.memory.local::<i32>(4);
        let aty = self.external.c.memory.local::<i32>(4);
        let mut bitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut extCombOp: u32 = 0;
        let mut mmr: u32 = 0;
        let mut templ: u32 = 0;
        let mut tpgdOn: u32 = 0;
        'eoferror: {
            if self.JBIG2Stream_readULong(this, w) == 0 || self.JBIG2Stream_readULong(this, h) == 0 || self.JBIG2Stream_readULong(this, x) == 0 || self.JBIG2Stream_readULong(this, y) == 0 || self.JBIG2Stream_readUByte(this, segInfoFlags) == 0 {
                break 'eoferror;
            }
            if self.external.c.memory.get(w) == 0 || self.external.c.memory.get(h) == 0 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad bitmap size in JBIG2 generic region segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            if self.external.c.memory.get(w) / 10 > self.external.c.memory.get(this.pageW()) || self.external.c.memory.get(h) / 10 > self.external.c.memory.get(this.pageH()) || self.external.c.memory.get(x) / 10 > self.external.c.memory.get(this.pageW()) || self.external.c.memory.get(y) / 10 > self.external.c.memory.get(this.pageH()) {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Bad size or position in JBIG2 generic region segment"), &[]);
                self.external.c.memory.set(this.done(), 1);
                self.external.c.memory.leave(frame);
                return;
            }
            extCombOp = self.external.c.memory.get(segInfoFlags) & 7;
            if self.JBIG2Stream_readUByte(this, flags) == 0 {
                break 'eoferror;
            }
            mmr = self.external.c.memory.get(flags) & 1;
            templ = self.external.c.memory.get(flags) >> 1 & 3;
            tpgdOn = self.external.c.memory.get(flags) >> 3 & 1;
            if mmr == 0 {
                if templ == 0 {
                    if self.JBIG2Stream_readByte(this, atx) == 0 || self.JBIG2Stream_readByte(this, aty) == 0 || self.JBIG2Stream_readByte(this, atx.at(1)) == 0 || self.JBIG2Stream_readByte(this, aty.at(1)) == 0 || self.JBIG2Stream_readByte(this, atx.at(2)) == 0 || self.JBIG2Stream_readByte(this, aty.at(2)) == 0 || self.JBIG2Stream_readByte(this, atx.at(3)) == 0 || self.JBIG2Stream_readByte(this, aty.at(3)) == 0 {
                        break 'eoferror;
                    }
                } else if self.JBIG2Stream_readByte(this, atx) == 0 || self.JBIG2Stream_readByte(this, aty) == 0 {
                    break 'eoferror;
                }
            }
            if mmr == 0 {
                self.JBIG2Stream_resetGenericStats(this, templ, Ptr::null());
                self.JArithmeticDecoder_start(self.external.c.memory.get(this.arithDecoder()));
            }
            bitmap = self.JBIG2Stream_readGenericBitmap(this, mmr as i32, self.external.c.memory.get(w) as i32, self.external.c.memory.get(h) as i32, templ as i32, tpgdOn as i32, 0, Ptr::null(), atx, aty, (if mmr != 0 { length.wrapping_sub(18) } else { 0 }) as i32);
            if imm != 0 {
                if self.external.c.memory.get(this.pageH()) == 4294967295 && self.external.c.memory.get(y).wrapping_add(self.external.c.memory.get(h)) > self.external.c.memory.get(this.curPageH()) {
                    self.JBIG2Bitmap_expand(self.external.c.memory.get(this.pageBitmap()), self.external.c.memory.get(y).wrapping_add(self.external.c.memory.get(h)) as i32, self.external.c.memory.get(this.pageDefPixel()));
                }
                self.JBIG2Bitmap_combine(self.external.c.memory.get(this.pageBitmap()), bitmap, self.external.c.memory.get(x) as i32, self.external.c.memory.get(y) as i32, extCombOp);
                self.JBIG2Bitmap_delete(bitmap);
            } else {
                self.JBIG2Segment_setSegNum(bitmap.cast::<JBIG2Segment>(), segNum);
                self.GList_append(self.external.c.memory.get(this.segments()), bitmap.cast::<Void>());
            }
            if imm != 0 && length == 4294967295 {
                self.JBIG2Stream_readULong(this, rowCount);
            }
            self.external.c.memory.leave(frame);
            return;
        }
        let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_3, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Stream_readGenericRefinementRegionSeg(&mut self, this: Ptr<JBIG2Stream>, segNum: u32, imm: i32, lossless: i32, length: u32, refSegs: Ptr<u32>, nRefSegs: u32) {
        let frame = self.external.c.memory.enter();
        let w = self.external.c.memory.local::<u32>(1);
        let h = self.external.c.memory.local::<u32>(1);
        let x = self.external.c.memory.local::<u32>(1);
        let y = self.external.c.memory.local::<u32>(1);
        let segInfoFlags = self.external.c.memory.local::<u32>(1);
        let flags = self.external.c.memory.local::<u32>(1);
        let atx = self.external.c.memory.local::<i32>(2);
        let aty = self.external.c.memory.local::<i32>(2);
        let mut bitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut refBitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut extCombOp: u32 = 0;
        let mut templ: u32 = 0;
        let mut tpgrOn: u32 = 0;
        let mut seg: Ptr<JBIG2Segment> = Ptr::null();
        'eoferror: {
            if self.JBIG2Stream_readULong(this, w) == 0 || self.JBIG2Stream_readULong(this, h) == 0 || self.JBIG2Stream_readULong(this, x) == 0 || self.JBIG2Stream_readULong(this, y) == 0 || self.JBIG2Stream_readUByte(this, segInfoFlags) == 0 {
                break 'eoferror;
            }
            if self.external.c.memory.get(w) == 0 || self.external.c.memory.get(h) == 0 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad size in JBIG2 generic refinement region segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            if self.external.c.memory.get(w) / 10 > self.external.c.memory.get(this.pageW()) || self.external.c.memory.get(h) / 10 > self.external.c.memory.get(this.pageH()) || self.external.c.memory.get(x) / 10 > self.external.c.memory.get(this.pageW()) || self.external.c.memory.get(y) / 10 > self.external.c.memory.get(this.pageH()) {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Bad size or position in JBIG2 generic refinement region segment"), &[]);
                self.external.c.memory.set(this.done(), 1);
                self.external.c.memory.leave(frame);
                return;
            }
            extCombOp = self.external.c.memory.get(segInfoFlags) & 7;
            if self.JBIG2Stream_readUByte(this, flags) == 0 {
                break 'eoferror;
            }
            templ = self.external.c.memory.get(flags) & 1;
            tpgrOn = self.external.c.memory.get(flags) >> 1 & 1;
            if templ == 0 {
                if self.JBIG2Stream_readByte(this, atx) == 0 || self.JBIG2Stream_readByte(this, aty) == 0 || self.JBIG2Stream_readByte(this, atx.at(1)) == 0 || self.JBIG2Stream_readByte(this, aty.at(1)) == 0 {
                    break 'eoferror;
                }
            }
            if nRefSegs == 0 || imm != 0 {
                if self.external.c.memory.get(this.pageH()) == 4294967295 && self.external.c.memory.get(y).wrapping_add(self.external.c.memory.get(h)) > self.external.c.memory.get(this.curPageH()) {
                    self.JBIG2Bitmap_expand(self.external.c.memory.get(this.pageBitmap()), self.external.c.memory.get(y).wrapping_add(self.external.c.memory.get(h)) as i32, self.external.c.memory.get(this.pageDefPixel()));
                }
            }
            if nRefSegs > 1 {
                let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_3, c!(b"Bad reference in JBIG2 generic refinement segment"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            if nRefSegs == 1 {
                seg = self.JBIG2Stream_findSegment(this, self.external.c.memory.get(refSegs));
                if seg.is_null() || self.JBIG2Segment_getType_virtual(seg) as i32 != 0 {
                    let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_4, c!(b"Bad bitmap reference in JBIG2 generic refinement segment"), &[]);
                    self.external.c.memory.leave(frame);
                    return;
                }
                refBitmap = seg.cast::<JBIG2Bitmap>();
            } else {
                refBitmap = self.JBIG2Bitmap_getSlice(self.external.c.memory.get(this.pageBitmap()), self.external.c.memory.get(x), self.external.c.memory.get(y), self.external.c.memory.get(w), self.external.c.memory.get(h));
            }
            self.JBIG2Stream_resetRefinementStats(this, templ, Ptr::null());
            self.JArithmeticDecoder_start(self.external.c.memory.get(this.arithDecoder()));
            bitmap = self.JBIG2Stream_readGenericRefinementRegion(this, self.external.c.memory.get(w) as i32, self.external.c.memory.get(h) as i32, templ as i32, tpgrOn as i32, refBitmap, 0, 0, atx, aty);
            if imm != 0 {
                self.JBIG2Bitmap_combine(self.external.c.memory.get(this.pageBitmap()), bitmap, self.external.c.memory.get(x) as i32, self.external.c.memory.get(y) as i32, extCombOp);
                self.JBIG2Bitmap_delete(bitmap);
            } else {
                self.JBIG2Segment_setSegNum(bitmap.cast::<JBIG2Segment>(), segNum);
                self.GList_append(self.external.c.memory.get(this.segments()), bitmap.cast::<Void>());
            }
            if nRefSegs == 1 {
                self.JBIG2Stream_discardSegment(this, self.external.c.memory.get(refSegs));
            } else {
                self.JBIG2Bitmap_delete(refBitmap);
            }
            self.external.c.memory.leave(frame);
            return;
        }
        let value_5 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_5, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Stream_readPageInfoSeg(&mut self, this: Ptr<JBIG2Stream>, length: u32) {
        let frame = self.external.c.memory.enter();
        let xRes = self.external.c.memory.local::<u32>(1);
        let yRes = self.external.c.memory.local::<u32>(1);
        let flags = self.external.c.memory.local::<u32>(1);
        let striping = self.external.c.memory.local::<u32>(1);
        'eoferror: {
            if self.JBIG2Stream_readULong(this, this.pageW()) == 0 || self.JBIG2Stream_readULong(this, this.pageH()) == 0 || self.JBIG2Stream_readULong(this, xRes) == 0 || self.JBIG2Stream_readULong(this, yRes) == 0 || self.JBIG2Stream_readUByte(this, flags) == 0 || self.JBIG2Stream_readUWord(this, striping) == 0 {
                break 'eoferror;
            }
            if self.external.c.memory.get(this.pageW()) == 0 || self.external.c.memory.get(this.pageH()) == 0 || self.external.c.memory.get(this.pageW()) > 2147483647 / self.external.c.memory.get(this.pageW()) {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad page size in JBIG2 stream"), &[]);
                self.external.c.memory.leave(frame);
                return;
            }
            self.external.c.memory.set(this.pageDefPixel(), self.external.c.memory.get(flags) >> 2 & 1);
            self.external.c.memory.set(this.defCombOp(), self.external.c.memory.get(flags) >> 3 & 3);
            if !self.external.c.memory.get(this.pageBitmap()).is_null() {
                self.JBIG2Bitmap_delete(self.external.c.memory.get(this.pageBitmap()));
            }
            if self.external.c.memory.get(this.pageH()) == 4294967295 {
                self.external.c.memory.set(this.curPageH(), self.external.c.memory.get(striping) & 32767);
            } else {
                self.external.c.memory.set(this.curPageH(), self.external.c.memory.get(this.pageH()));
            }
            let value_2 = self.JBIG2Bitmap_new(0, self.external.c.memory.get(this.pageW()) as i32, self.external.c.memory.get(this.curPageH()) as i32);
            self.external.c.memory.set(this.pageBitmap(), value_2);
            if self.external.c.memory.get(this.pageDefPixel()) != 0 {
                self.JBIG2Bitmap_clearToOne(self.external.c.memory.get(this.pageBitmap()));
            } else {
                self.JBIG2Bitmap_clearToZero(self.external.c.memory.get(this.pageBitmap()));
            }
            self.external.c.memory.leave(frame);
            return;
        }
        let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_3, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Stream_readEndOfStripeSeg(&mut self, this: Ptr<JBIG2Stream>, length: u32) {
        let value = self.Stream_discardChars_virtual(self.external.c.memory.get(this.curStr()), length);
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(value));
    }

    fn JBIG2Stream_readProfilesSeg(&mut self, this: Ptr<JBIG2Stream>, length: u32) {
        let value = self.Stream_discardChars_virtual(self.external.c.memory.get(this.curStr()), length);
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(value));
    }

    fn JBIG2Stream_readCodeTableSeg(&mut self, this: Ptr<JBIG2Stream>, segNum: u32, length: u32) {
        let frame = self.external.c.memory.enter();
        let flags = self.external.c.memory.local::<u32>(1);
        let lowVal = self.external.c.memory.local::<i32>(1);
        let highVal = self.external.c.memory.local::<i32>(1);
        let mut huffTab: Ptr<JBIG2HuffmanTable> = Ptr::null();
        let mut oob: u32 = 0;
        let mut prefixBits: u32 = 0;
        let mut rangeBits: u32 = 0;
        let mut val: i32 = 0;
        let mut huffTabSize: u32 = 0;
        let mut i: u32 = 0;
        'eoferror: {
            if self.JBIG2Stream_readUByte(this, flags) == 0 || self.JBIG2Stream_readLong(this, lowVal) == 0 || self.JBIG2Stream_readLong(this, highVal) == 0 {
                break 'eoferror;
            }
            oob = self.external.c.memory.get(flags) & 1;
            prefixBits = (self.external.c.memory.get(flags) >> 1 & 7).wrapping_add(1);
            rangeBits = (self.external.c.memory.get(flags) >> 4 & 7).wrapping_add(1);
            self.JBIG2HuffmanDecoder_reset(self.external.c.memory.get(this.huffDecoder()));
            huffTabSize = 8;
            huffTab = self.gmallocn(huffTabSize as i32, 16).cast::<JBIG2HuffmanTable>();
            i = 0;
            val = self.external.c.memory.get(lowVal);
            while val < self.external.c.memory.get(highVal) {
                if i == huffTabSize {
                    huffTabSize = huffTabSize.wrapping_mul(2);
                    huffTab = self.greallocn(huffTab.cast::<Void>(), huffTabSize as i32, 16).cast::<JBIG2HuffmanTable>();
                }
                self.external.c.memory.set(huffTab.at(i).val(), val);
                let value = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), prefixBits);
                self.external.c.memory.set(huffTab.at(i).prefixLen(), value);
                let value_2 = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), rangeBits);
                self.external.c.memory.set(huffTab.at(i).rangeLen(), value_2);
                val += 1_i32 << self.external.c.memory.get(huffTab.at(i).rangeLen());
                i = i.wrapping_add(1);
            }
            if i.wrapping_add(oob).wrapping_add(3) > huffTabSize {
                huffTabSize = i.wrapping_add(oob).wrapping_add(3);
                huffTab = self.greallocn(huffTab.cast::<Void>(), huffTabSize as i32, 16).cast::<JBIG2HuffmanTable>();
            }
            self.external.c.memory.set(huffTab.at(i).val(), self.external.c.memory.get(lowVal) - 1);
            let value_3 = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), prefixBits);
            self.external.c.memory.set(huffTab.at(i).prefixLen(), value_3);
            self.external.c.memory.set(huffTab.at(i).rangeLen(), 4294967293);
            i = i.wrapping_add(1);
            self.external.c.memory.set(huffTab.at(i).val(), self.external.c.memory.get(highVal));
            let value_4 = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), prefixBits);
            self.external.c.memory.set(huffTab.at(i).prefixLen(), value_4);
            self.external.c.memory.set(huffTab.at(i).rangeLen(), 32);
            i = i.wrapping_add(1);
            if oob != 0 {
                self.external.c.memory.set(huffTab.at(i).val(), 0);
                let value_5 = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), prefixBits);
                self.external.c.memory.set(huffTab.at(i).prefixLen(), value_5);
                self.external.c.memory.set(huffTab.at(i).rangeLen(), 4294967294);
                i = i.wrapping_add(1);
            }
            self.external.c.memory.set(huffTab.at(i).val(), 0);
            self.external.c.memory.set(huffTab.at(i).prefixLen(), 0);
            self.external.c.memory.set(huffTab.at(i).rangeLen(), 4294967295);
            self.JBIG2HuffmanDecoder_buildTable(self.external.c.memory.get(this.huffDecoder()), huffTab, i);
            let value_6 = self.JBIG2CodeTable_new(segNum, huffTab).cast::<Void>();
            self.GList_append(self.external.c.memory.get(this.segments()), value_6);
            self.external.c.memory.leave(frame);
            return;
        }
        let value_7 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_7, c!(b"Unexpected EOF in JBIG2 stream"), &[]);
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Stream_readExtensionSeg(&mut self, this: Ptr<JBIG2Stream>, length: u32) {
        let value = self.Stream_discardChars_virtual(self.external.c.memory.get(this.curStr()), length);
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(value));
    }

    fn JBIG2HuffmanDecoder_getByteCounter(&mut self, this: Ptr<JBIG2HuffmanDecoder>) -> u32 {
        self.external.c.memory.get(this.byteCounter())
    }

    fn JBIG2MMRDecoder_getByteCounter(&mut self, this: Ptr<JBIG2MMRDecoder>) -> u32 {
        self.external.c.memory.get(this.byteCounter())
    }

    fn JBIG2HuffmanDecoder_init(&mut self, this: Ptr<JBIG2HuffmanDecoder>) {
        self.external.c.memory.set(this.str(), Ptr::null());
        self.external.c.memory.set(this.byteCounter(), 0);
        self.JBIG2HuffmanDecoder_reset(this);
    }

    fn JBIG2MMRDecoder_init(&mut self, this: Ptr<JBIG2MMRDecoder>) {
        self.external.c.memory.set(this.str(), Ptr::null());
        self.external.c.memory.set(this.byteCounter(), 0);
        self.JBIG2MMRDecoder_reset(this);
    }

    fn JBIG2Stream_readByte(&mut self, this: Ptr<JBIG2Stream>, x: Ptr<i32>) -> i32 {
        let mut c0: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
        if c0 == -1 {
            return 0;
        }
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
        self.external.c.memory.set(x, c0);
        if c0 & 128 != 0 {
            self.external.c.memory.set(x, self.external.c.memory.get(x) | -256);
        }
        1
    }

    fn JBIG2Stream_findSegment(&mut self, this: Ptr<JBIG2Stream>, segNum: u32) -> Ptr<JBIG2Segment> {
        let mut seg: Ptr<JBIG2Segment> = Ptr::null();
        let mut i: i32 = 0;
        i = 0;
        while i < self.GList_getLength(self.external.c.memory.get(this.globalSegments())) {
            seg = self.GList_get(self.external.c.memory.get(this.globalSegments()), i).cast::<JBIG2Segment>();
            if self.JBIG2Segment_getSegNum(seg) == segNum {
                return seg;
            }
            i += 1;
        }
        i = 0;
        while i < self.GList_getLength(self.external.c.memory.get(this.segments())) {
            seg = self.GList_get(self.external.c.memory.get(this.segments()), i).cast::<JBIG2Segment>();
            if self.JBIG2Segment_getSegNum(seg) == segNum {
                return seg;
            }
            i += 1;
        }
        Ptr::null()
    }

    fn JBIG2SymbolDict_getSize(&mut self, this: Ptr<JBIG2SymbolDict>) -> u32 {
        self.external.c.memory.get(this.size())
    }

    fn JBIG2SymbolDict_getBitmap(&mut self, this: Ptr<JBIG2SymbolDict>, idx: u32) -> Ptr<JBIG2Bitmap> {
        self.external.c.memory.get(self.external.c.memory.get(this.bitmaps()).at(idx))
    }

    fn JBIG2CodeTable_getHuffTable(&mut self, this: Ptr<JBIG2CodeTable>) -> Ptr<JBIG2HuffmanTable> {
        self.external.c.memory.get(this.table())
    }

    fn JBIG2HuffmanDecoder_reset(&mut self, this: Ptr<JBIG2HuffmanDecoder>) {
        self.external.c.memory.set(this.buf(), 0);
        self.external.c.memory.set(this.bufLen(), 0);
    }

    fn JBIG2SymbolDict_getGenericRegionStats(&mut self, this: Ptr<JBIG2SymbolDict>) -> Ptr<JArithmeticDecoderStats> {
        self.external.c.memory.get(this.genericRegionStats())
    }

    fn JBIG2Stream_resetGenericStats(&mut self, this: Ptr<JBIG2Stream>, templ: u32, prevStats: Ptr<JArithmeticDecoderStats>) {
        let mut size: i32 = 0;
        size = self.external.c.memory.get(self.external.c.contextSize.at(templ));
        if !prevStats.is_null() && self.JArithmeticDecoderStats_getContextSize(prevStats) == size {
            if self.JArithmeticDecoderStats_getContextSize(self.external.c.memory.get(this.genericRegionStats())) == size {
                self.JArithmeticDecoderStats_copyFrom(self.external.c.memory.get(this.genericRegionStats()), prevStats);
            } else {
                self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.genericRegionStats()));
                let value = self.JArithmeticDecoderStats_copy(prevStats);
                self.external.c.memory.set(this.genericRegionStats(), value);
            }
        } else if self.JArithmeticDecoderStats_getContextSize(self.external.c.memory.get(this.genericRegionStats())) == size {
            self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.genericRegionStats()));
        } else {
            self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.genericRegionStats()));
            let value_2 = self.JArithmeticDecoderStats_new(1_i32 << size);
            self.external.c.memory.set(this.genericRegionStats(), value_2);
        }
    }

    fn JBIG2Stream_resetIntStats(&mut self, this: Ptr<JBIG2Stream>, symCodeLen: i32) {
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iadhStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iadwStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iaexStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iaaiStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iadtStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iaitStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iafsStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iadsStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iardxStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iardyStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iardwStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iardhStats()));
        self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iariStats()));
        if self.JArithmeticDecoderStats_getContextSize(self.external.c.memory.get(this.iaidStats())) == 1_i32 << symCodeLen + 1 {
            self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.iaidStats()));
        } else {
            self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.iaidStats()));
            let value = self.JArithmeticDecoderStats_new(1_i32 << symCodeLen + 1);
            self.external.c.memory.set(this.iaidStats(), value);
        }
    }

    fn JBIG2SymbolDict_getRefinementRegionStats(&mut self, this: Ptr<JBIG2SymbolDict>) -> Ptr<JArithmeticDecoderStats> {
        self.external.c.memory.get(this.refinementRegionStats())
    }

    fn JBIG2Stream_resetRefinementStats(&mut self, this: Ptr<JBIG2Stream>, templ: u32, prevStats: Ptr<JArithmeticDecoderStats>) {
        let mut size: i32 = 0;
        size = self.external.c.memory.get(self.external.c.refContextSize.at(templ));
        if !prevStats.is_null() && self.JArithmeticDecoderStats_getContextSize(prevStats) == size {
            if self.JArithmeticDecoderStats_getContextSize(self.external.c.memory.get(this.refinementRegionStats())) == size {
                self.JArithmeticDecoderStats_copyFrom(self.external.c.memory.get(this.refinementRegionStats()), prevStats);
            } else {
                self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.refinementRegionStats()));
                let value = self.JArithmeticDecoderStats_copy(prevStats);
                self.external.c.memory.set(this.refinementRegionStats(), value);
            }
        } else if self.JArithmeticDecoderStats_getContextSize(self.external.c.memory.get(this.refinementRegionStats())) == size {
            self.JArithmeticDecoderStats_reset(self.external.c.memory.get(this.refinementRegionStats()));
        } else {
            self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.refinementRegionStats()));
            let value_2 = self.JArithmeticDecoderStats_new(1_i32 << size);
            self.external.c.memory.set(this.refinementRegionStats(), value_2);
        }
    }

    fn JBIG2HuffmanDecoder_decodeInt(&mut self, this: Ptr<JBIG2HuffmanDecoder>, x: Ptr<i32>, table: Ptr<JBIG2HuffmanTable>) -> i32 {
        let mut i: u32 = 0;
        let mut len: u32 = 0;
        let mut prefix: u32 = 0;
        i = 0;
        len = 0;
        prefix = 0;
        while self.external.c.memory.get(table.at(i).rangeLen()) != 4294967295 {
            while len < self.external.c.memory.get(table.at(i).prefixLen()) {
                prefix = prefix << 1 | self.JBIG2HuffmanDecoder_readBit(this);
                len = len.wrapping_add(1);
            }
            if prefix == self.external.c.memory.get(table.at(i).prefix()) {
                if self.external.c.memory.get(table.at(i).rangeLen()) == 4294967294 {
                    return 0;
                }
                if self.external.c.memory.get(table.at(i).rangeLen()) == 4294967293 {
                    let value = (self.external.c.memory.get(table.at(i).val()) as u32).wrapping_sub(self.JBIG2HuffmanDecoder_readBits(this, 32)) as i32;
                    self.external.c.memory.set(x, value);
                } else if self.external.c.memory.get(table.at(i).rangeLen()) > 0 {
                    let value_2 = (self.external.c.memory.get(table.at(i).val()) as u32).wrapping_add(self.JBIG2HuffmanDecoder_readBits(this, self.external.c.memory.get(table.at(i).rangeLen()))) as i32;
                    self.external.c.memory.set(x, value_2);
                } else {
                    self.external.c.memory.set(x, self.external.c.memory.get(table.at(i).val()));
                }
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }

    fn JBIG2HuffmanDecoder_readBits(&mut self, this: Ptr<JBIG2HuffmanDecoder>, n: u32) -> u32 {
        let mut x: u32 = 0;
        let mut mask: u32 = 0;
        let mut nLeft: u32 = 0;
        mask = if n == 32 { 4294967295 } else { ((1_i32 << n) - 1) as u32 };
        if self.external.c.memory.get(this.bufLen()) >= n {
            x = self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(n) & mask;
            self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_sub(n));
        } else {
            x = self.external.c.memory.get(this.buf()) & ((1_i32 << self.external.c.memory.get(this.bufLen())) - 1) as u32;
            nLeft = n.wrapping_sub(self.external.c.memory.get(this.bufLen()));
            self.external.c.memory.set(this.bufLen(), 0);
            while nLeft >= 8 {
                x = x << 8 | (self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) & 255) as u32;
                self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
                nLeft = nLeft.wrapping_sub(8);
            }
            if nLeft > 0 {
                let value = self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) as u32;
                self.external.c.memory.set(this.buf(), value);
                self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
                self.external.c.memory.set(this.bufLen(), 8_u32.wrapping_sub(nLeft));
                x = x << nLeft | self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()) & ((1_i32 << nLeft) - 1) as u32;
            }
        }
        x
    }

    fn JBIG2Stream_readGenericRefinementRegion(&mut self, this: Ptr<JBIG2Stream>, w: i32, h: i32, templ: i32, tpgrOn: i32, refBitmap: Ptr<JBIG2Bitmap>, refDX: i32, refDY: i32, atx: Ptr<i32>, aty: Ptr<i32>) -> Ptr<JBIG2Bitmap> {
        let frame = self.external.c.memory.enter();
        let cxPtr0 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let cxPtr1 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let cxPtr2 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let cxPtr3 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let cxPtr4 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let cxPtr5 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let cxPtr6 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let tpgrCXPtr0 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let tpgrCXPtr1 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let tpgrCXPtr2 = self.external.c.memory.local::<JBIG2BitmapPtr>(1);
        let mut bitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut ltp: i32 = 0;
        let mut ltpCX: u32 = 0;
        let mut cx: u32 = 0;
        let mut cx0: u32 = 0;
        let mut cx2: u32 = 0;
        let mut cx3: u32 = 0;
        let mut cx4: u32 = 0;
        let mut tpgrCX0: u32 = 0;
        let mut tpgrCX1: u32 = 0;
        let mut tpgrCX2: u32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut pix: i32 = 0;
        bitmap = self.JBIG2Bitmap_new(0, w, h);
        self.JBIG2Bitmap_clearToZero(bitmap);
        if templ != 0 {
            ltpCX = 8;
        } else {
            ltpCX = 16;
        }
        ltp = 0;
        y = 0;
        while y < h {
            if templ != 0 {
                self.JBIG2Bitmap_getPixelPtr(bitmap, 0, y - 1, cxPtr0);
                cx0 = self.JBIG2Bitmap_nextPixel(bitmap, cxPtr0) as u32;
                self.JBIG2Bitmap_getPixelPtr(bitmap, -1, y, cxPtr1);
                self.JBIG2Bitmap_getPixelPtr(refBitmap, -refDX, y - 1 - refDY, cxPtr2);
                self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y - refDY, cxPtr3);
                cx3 = self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr3) as u32;
                cx3 = cx3 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr3) as u32;
                self.JBIG2Bitmap_getPixelPtr(refBitmap, -refDX, y + 1 - refDY, cxPtr4);
                cx4 = self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr4) as u32;
                tpgrCX2 = 0;
                tpgrCX1 = tpgrCX2;
                tpgrCX0 = tpgrCX1;
                if tpgrOn != 0 {
                    self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y - 1 - refDY, tpgrCXPtr0);
                    tpgrCX0 = self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr0) as u32;
                    tpgrCX0 = tpgrCX0 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr0) as u32;
                    tpgrCX0 = tpgrCX0 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr0) as u32;
                    self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y - refDY, tpgrCXPtr1);
                    tpgrCX1 = self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr1) as u32;
                    tpgrCX1 = tpgrCX1 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr1) as u32;
                    tpgrCX1 = tpgrCX1 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr1) as u32;
                    self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y + 1 - refDY, tpgrCXPtr2);
                    tpgrCX2 = self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr2) as u32;
                    tpgrCX2 = tpgrCX2 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr2) as u32;
                    tpgrCX2 = tpgrCX2 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr2) as u32;
                } else {
                    let value = Ptr::null();
                    self.external.c.memory.set(tpgrCXPtr2.p(), value);
                    let value_2 = value;
                    self.external.c.memory.set(tpgrCXPtr1.p(), value_2);
                    self.external.c.memory.set(tpgrCXPtr0.p(), value_2);
                    self.external.c.memory.set(tpgrCXPtr2.shift(), 0);
                    self.external.c.memory.set(tpgrCXPtr1.shift(), 0);
                    self.external.c.memory.set(tpgrCXPtr0.shift(), 0);
                    self.external.c.memory.set(tpgrCXPtr2.x(), 0);
                    self.external.c.memory.set(tpgrCXPtr1.x(), 0);
                    self.external.c.memory.set(tpgrCXPtr0.x(), 0);
                }
                x = 0;
                while x < w {
                    'step: {
                        cx0 = (cx0 << 1 | self.JBIG2Bitmap_nextPixel(bitmap, cxPtr0) as u32) & 7;
                        cx3 = (cx3 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr3) as u32) & 7;
                        cx4 = (cx4 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr4) as u32) & 3;
                        if tpgrOn != 0 {
                            tpgrCX0 = (tpgrCX0 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr0) as u32) & 7;
                            tpgrCX1 = (tpgrCX1 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr1) as u32) & 7;
                            tpgrCX2 = (tpgrCX2 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr2) as u32) & 7;
                            if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), ltpCX, self.external.c.memory.get(this.refinementRegionStats())) != 0 {
                                ltp = i32::from(ltp == 0);
                            }
                            if tpgrCX0 == 0 && tpgrCX1 == 0 && tpgrCX2 == 0 {
                                self.JBIG2Bitmap_clearPixel(bitmap, x, y);
                                break 'step;
                            } else if tpgrCX0 == 7 && tpgrCX1 == 7 && tpgrCX2 == 7 {
                                self.JBIG2Bitmap_setPixel(bitmap, x, y);
                                break 'step;
                            }
                        }
                        cx = cx0 << 7 | (self.JBIG2Bitmap_nextPixel(bitmap, cxPtr1) << 6) as u32 | (self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr2) << 5) as u32 | cx3 << 2 | cx4;
                        pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.refinementRegionStats()));
                        if pix != 0 {
                            self.JBIG2Bitmap_setPixel(bitmap, x, y);
                        }
                    }
                    x += 1;
                }
            } else {
                self.JBIG2Bitmap_getPixelPtr(bitmap, 0, y - 1, cxPtr0);
                cx0 = self.JBIG2Bitmap_nextPixel(bitmap, cxPtr0) as u32;
                self.JBIG2Bitmap_getPixelPtr(bitmap, -1, y, cxPtr1);
                self.JBIG2Bitmap_getPixelPtr(refBitmap, -refDX, y - 1 - refDY, cxPtr2);
                cx2 = self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr2) as u32;
                self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y - refDY, cxPtr3);
                cx3 = self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr3) as u32;
                cx3 = cx3 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr3) as u32;
                self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y + 1 - refDY, cxPtr4);
                cx4 = self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr4) as u32;
                cx4 = cx4 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr4) as u32;
                self.JBIG2Bitmap_getPixelPtr(bitmap, self.external.c.memory.get(atx), y + self.external.c.memory.get(aty), cxPtr5);
                self.JBIG2Bitmap_getPixelPtr(refBitmap, self.external.c.memory.get(atx.at(1)) - refDX, y + self.external.c.memory.get(aty.at(1)) - refDY, cxPtr6);
                tpgrCX2 = 0;
                tpgrCX1 = tpgrCX2;
                tpgrCX0 = tpgrCX1;
                if tpgrOn != 0 {
                    self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y - 1 - refDY, tpgrCXPtr0);
                    tpgrCX0 = self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr0) as u32;
                    tpgrCX0 = tpgrCX0 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr0) as u32;
                    tpgrCX0 = tpgrCX0 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr0) as u32;
                    self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y - refDY, tpgrCXPtr1);
                    tpgrCX1 = self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr1) as u32;
                    tpgrCX1 = tpgrCX1 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr1) as u32;
                    tpgrCX1 = tpgrCX1 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr1) as u32;
                    self.JBIG2Bitmap_getPixelPtr(refBitmap, -1 - refDX, y + 1 - refDY, tpgrCXPtr2);
                    tpgrCX2 = self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr2) as u32;
                    tpgrCX2 = tpgrCX2 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr2) as u32;
                    tpgrCX2 = tpgrCX2 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr2) as u32;
                } else {
                    let value_3 = Ptr::null();
                    self.external.c.memory.set(tpgrCXPtr2.p(), value_3);
                    let value_4 = value_3;
                    self.external.c.memory.set(tpgrCXPtr1.p(), value_4);
                    self.external.c.memory.set(tpgrCXPtr0.p(), value_4);
                    self.external.c.memory.set(tpgrCXPtr2.shift(), 0);
                    self.external.c.memory.set(tpgrCXPtr1.shift(), 0);
                    self.external.c.memory.set(tpgrCXPtr0.shift(), 0);
                    self.external.c.memory.set(tpgrCXPtr2.x(), 0);
                    self.external.c.memory.set(tpgrCXPtr1.x(), 0);
                    self.external.c.memory.set(tpgrCXPtr0.x(), 0);
                }
                x = 0;
                while x < w {
                    'step_2: {
                        cx0 = (cx0 << 1 | self.JBIG2Bitmap_nextPixel(bitmap, cxPtr0) as u32) & 3;
                        cx2 = (cx2 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr2) as u32) & 3;
                        cx3 = (cx3 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr3) as u32) & 7;
                        cx4 = (cx4 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr4) as u32) & 7;
                        if tpgrOn != 0 {
                            tpgrCX0 = (tpgrCX0 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr0) as u32) & 7;
                            tpgrCX1 = (tpgrCX1 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr1) as u32) & 7;
                            tpgrCX2 = (tpgrCX2 << 1 | self.JBIG2Bitmap_nextPixel(refBitmap, tpgrCXPtr2) as u32) & 7;
                            if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), ltpCX, self.external.c.memory.get(this.refinementRegionStats())) != 0 {
                                ltp = i32::from(ltp == 0);
                            }
                            if tpgrCX0 == 0 && tpgrCX1 == 0 && tpgrCX2 == 0 {
                                self.JBIG2Bitmap_clearPixel(bitmap, x, y);
                                break 'step_2;
                            } else if tpgrCX0 == 7 && tpgrCX1 == 7 && tpgrCX2 == 7 {
                                self.JBIG2Bitmap_setPixel(bitmap, x, y);
                                break 'step_2;
                            }
                        }
                        cx = cx0 << 11 | (self.JBIG2Bitmap_nextPixel(bitmap, cxPtr1) << 10) as u32 | cx2 << 8 | cx3 << 5 | cx4 << 2 | (self.JBIG2Bitmap_nextPixel(bitmap, cxPtr5) << 1) as u32 | self.JBIG2Bitmap_nextPixel(refBitmap, cxPtr6) as u32;
                        pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.refinementRegionStats()));
                        if pix != 0 {
                            self.JBIG2Bitmap_setPixel(bitmap, x, y);
                        }
                    }
                    x += 1;
                }
            }
            y += 1;
        }
        let result = bitmap;
        self.external.c.memory.leave(frame);
        result
    }

    fn JBIG2Stream_readTextRegion(&mut self, this: Ptr<JBIG2Stream>, huff: i32, refine: i32, w: i32, h: i32, numInstances: u32, logStrips: u32, numSyms: i32, symCodeTab: Ptr<JBIG2HuffmanTable>, symCodeLen: u32, syms: Ptr<Ptr<JBIG2Bitmap>>, defPixel: u32, combOp: u32, transposed: u32, refCorner: u32, sOffset: i32, huffFSTable: Ptr<JBIG2HuffmanTable>, huffDSTable: Ptr<JBIG2HuffmanTable>, huffDTTable: Ptr<JBIG2HuffmanTable>, huffRDWTable: Ptr<JBIG2HuffmanTable>, huffRDHTable: Ptr<JBIG2HuffmanTable>, huffRDXTable: Ptr<JBIG2HuffmanTable>, huffRDYTable: Ptr<JBIG2HuffmanTable>, huffRSizeTable: Ptr<JBIG2HuffmanTable>, templ: u32, atx: Ptr<i32>, aty: Ptr<i32>) -> Ptr<JBIG2Bitmap> {
        let frame = self.external.c.memory.enter();
        let t = self.external.c.memory.local::<i32>(1);
        let dt = self.external.c.memory.local::<i32>(1);
        let ds = self.external.c.memory.local::<i32>(1);
        let j = self.external.c.memory.local::<i32>(1);
        let rdw = self.external.c.memory.local::<i32>(1);
        let rdh = self.external.c.memory.local::<i32>(1);
        let rdx = self.external.c.memory.local::<i32>(1);
        let rdy = self.external.c.memory.local::<i32>(1);
        let ri = self.external.c.memory.local::<i32>(1);
        let bmSize = self.external.c.memory.local::<i32>(1);
        let mut bitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut symbolBitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut strips: u32 = 0;
        let mut tt: i32 = 0;
        let mut s: i32 = 0;
        let mut sFirst: i32 = 0;
        let mut refDX: i32 = 0;
        let mut refDY: i32 = 0;
        let mut symID: u32 = 0;
        let mut inst: u32 = 0;
        let mut bw: u32 = 0;
        let mut bh: u32 = 0;
        strips = (1_i32 << logStrips) as u32;
        bitmap = self.JBIG2Bitmap_new(0, w, h);
        if defPixel != 0 {
            self.JBIG2Bitmap_clearToOne(bitmap);
        } else {
            self.JBIG2Bitmap_clearToZero(bitmap);
        }
        if huff != 0 {
            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), t, huffDTTable);
        } else {
            self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), t, self.external.c.memory.get(this.iadtStats()));
        }
        self.external.c.memory.set(t, self.external.c.memory.get(t) * -(strips as i32));
        inst = 0;
        sFirst = 0;
        while inst < numInstances {
            if huff != 0 {
                if self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), dt, huffDTTable) == 0 {
                    break;
                }
            } else if self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), dt, self.external.c.memory.get(this.iadtStats())) == 0 {
                break;
            }
            self.external.c.memory.set(t, (self.external.c.memory.get(t) as u32).wrapping_add((self.external.c.memory.get(dt) as u32).wrapping_mul(strips)) as i32);
            if huff != 0 {
                if self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), ds, huffFSTable) == 0 {
                    break;
                }
            } else if self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), ds, self.external.c.memory.get(this.iafsStats())) == 0 {
                break;
            }
            sFirst += self.external.c.memory.get(ds);
            s = sFirst;
            while inst < numInstances {
                if strips == 1 {
                    self.external.c.memory.set(dt, 0);
                } else if huff != 0 {
                    let value = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), logStrips) as i32;
                    self.external.c.memory.set(dt, value);
                } else {
                    self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), dt, self.external.c.memory.get(this.iaitStats()));
                }
                tt = self.external.c.memory.get(t) + self.external.c.memory.get(dt);
                if huff != 0 {
                    if !symCodeTab.is_null() {
                        self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), j, symCodeTab);
                        symID = self.external.c.memory.get(j) as u32;
                    } else {
                        symID = self.JBIG2HuffmanDecoder_readBits(self.external.c.memory.get(this.huffDecoder()), symCodeLen);
                    }
                } else {
                    symID = self.JArithmeticDecoder_decodeIAID(self.external.c.memory.get(this.arithDecoder()), symCodeLen, self.external.c.memory.get(this.iaidStats()));
                }
                if symID >= numSyms as u32 {
                    let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_2, c!(b"Invalid symbol number in JBIG2 text region"), &[]);
                } else {
                    symbolBitmap = Ptr::null();
                    if refine != 0 {
                        if huff != 0 {
                            let value_3 = self.JBIG2HuffmanDecoder_readBit(self.external.c.memory.get(this.huffDecoder())) as i32;
                            self.external.c.memory.set(ri, value_3);
                        } else {
                            self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), ri, self.external.c.memory.get(this.iariStats()));
                        }
                    } else {
                        self.external.c.memory.set(ri, 0);
                    }
                    if self.external.c.memory.get(ri) != 0 {
                        if huff != 0 {
                            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), rdw, huffRDWTable);
                            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), rdh, huffRDHTable);
                            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), rdx, huffRDXTable);
                            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), rdy, huffRDYTable);
                            self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), bmSize, huffRSizeTable);
                            self.JBIG2HuffmanDecoder_reset(self.external.c.memory.get(this.huffDecoder()));
                            self.JArithmeticDecoder_start(self.external.c.memory.get(this.arithDecoder()));
                        } else {
                            self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), rdw, self.external.c.memory.get(this.iardwStats()));
                            self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), rdh, self.external.c.memory.get(this.iardhStats()));
                            self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), rdx, self.external.c.memory.get(this.iardxStats()));
                            self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), rdy, self.external.c.memory.get(this.iardyStats()));
                        }
                        refDX = (if self.external.c.memory.get(rdw) >= 0 { self.external.c.memory.get(rdw) } else { self.external.c.memory.get(rdw) - 1 }) / 2 + self.external.c.memory.get(rdx);
                        refDY = (if self.external.c.memory.get(rdh) >= 0 { self.external.c.memory.get(rdh) } else { self.external.c.memory.get(rdh) - 1 }) / 2 + self.external.c.memory.get(rdy);
                        let value_4 = self.external.c.memory.get(rdw) + self.JBIG2Bitmap_getWidth(self.external.c.memory.get(syms.at(symID)));
                        let value_5 = self.external.c.memory.get(rdh) + self.JBIG2Bitmap_getHeight(self.external.c.memory.get(syms.at(symID)));
                        symbolBitmap = self.JBIG2Stream_readGenericRefinementRegion(this, value_4, value_5, templ as i32, 0, self.external.c.memory.get(syms.at(symID)), refDX, refDY, atx, aty);
                    } else {
                        symbolBitmap = self.external.c.memory.get(syms.at(symID));
                    }
                    bw = (self.JBIG2Bitmap_getWidth(symbolBitmap) - 1) as u32;
                    bh = (self.JBIG2Bitmap_getHeight(symbolBitmap) - 1) as u32;
                    if transposed != 0 {
                        match refCorner {
                            0 => {
                                self.JBIG2Bitmap_combine(bitmap, symbolBitmap, tt, s, combOp);
                            }
                            1 => {
                                self.JBIG2Bitmap_combine(bitmap, symbolBitmap, tt, s, combOp);
                            }
                            2 => {
                                self.JBIG2Bitmap_combine(bitmap, symbolBitmap, (tt as u32).wrapping_sub(bw) as i32, s, combOp);
                            }
                            3 => {
                                self.JBIG2Bitmap_combine(bitmap, symbolBitmap, (tt as u32).wrapping_sub(bw) as i32, s, combOp);
                            }
                            _ => {}
                        }
                        s = (s as u32).wrapping_add(bh) as i32;
                    } else {
                        match refCorner {
                            0 => {
                                self.JBIG2Bitmap_combine(bitmap, symbolBitmap, s, (tt as u32).wrapping_sub(bh) as i32, combOp);
                            }
                            1 => {
                                self.JBIG2Bitmap_combine(bitmap, symbolBitmap, s, tt, combOp);
                            }
                            2 => {
                                self.JBIG2Bitmap_combine(bitmap, symbolBitmap, s, (tt as u32).wrapping_sub(bh) as i32, combOp);
                            }
                            3 => {
                                self.JBIG2Bitmap_combine(bitmap, symbolBitmap, s, tt, combOp);
                            }
                            _ => {}
                        }
                        s = (s as u32).wrapping_add(bw) as i32;
                    }
                    if self.external.c.memory.get(ri) != 0 {
                        self.JBIG2Bitmap_delete(symbolBitmap);
                    }
                }
                inst = inst.wrapping_add(1);
                if huff != 0 {
                    if self.JBIG2HuffmanDecoder_decodeInt(self.external.c.memory.get(this.huffDecoder()), ds, huffDSTable) == 0 {
                        break;
                    }
                } else if self.JArithmeticDecoder_decodeInt(self.external.c.memory.get(this.arithDecoder()), ds, self.external.c.memory.get(this.iadsStats())) == 0 {
                    break;
                }
                s += sOffset + self.external.c.memory.get(ds);
            }
        }
        let result = bitmap;
        self.external.c.memory.leave(frame);
        result
    }

    fn JBIG2Stream_readGenericBitmap(&mut self, this: Ptr<JBIG2Stream>, mmr: i32, mut w: i32, h: i32, templ: i32, tpgdOn: i32, useSkip: i32, skip: Ptr<JBIG2Bitmap>, atx: Ptr<i32>, aty: Ptr<i32>, mmrDataLength: i32) -> Ptr<JBIG2Bitmap> {
        let frame = self.external.c.memory.enter();
        let a0i = self.external.c.memory.local::<i32>(1);
        let mut bitmap: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut ltp: i32 = 0;
        let mut ltpCX: u32 = 0;
        let mut cx: u32 = 0;
        let mut cx0: u32 = 0;
        let mut cx1: u32 = 0;
        let mut cx2: u32 = 0;
        let mut refLine: Ptr<i32> = Ptr::null();
        let mut codingLine: Ptr<i32> = Ptr::null();
        let mut code1: i32 = 0;
        let mut code2: i32 = 0;
        let mut code3: i32 = 0;
        let mut p0: Ptr<u8> = Ptr::null();
        let mut p1: Ptr<u8> = Ptr::null();
        let mut p2: Ptr<u8> = Ptr::null();
        let mut pp: Ptr<u8> = Ptr::null();
        let mut atP0: Ptr<u8> = Ptr::null();
        let mut atP1: Ptr<u8> = Ptr::null();
        let mut atP2: Ptr<u8> = Ptr::null();
        let mut atP3: Ptr<u8> = Ptr::null();
        let mut buf0: u32 = 0;
        let mut buf1: u32 = 0;
        let mut buf2: u32 = 0;
        let mut atBuf0: u32 = 0;
        let mut atBuf1: u32 = 0;
        let mut atBuf2: u32 = 0;
        let mut atBuf3: u32 = 0;
        let mut atShift0: i32 = 0;
        let mut atShift1: i32 = 0;
        let mut atShift2: i32 = 0;
        let mut atShift3: i32 = 0;
        let mut mask: u8 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut x0: i32 = 0;
        let mut x1: i32 = 0;
        let mut b1i: i32 = 0;
        let mut blackPixels: i32 = 0;
        let mut pix: i32 = 0;
        let mut i: i32 = 0;
        bitmap = self.JBIG2Bitmap_new(0, w, h);
        self.JBIG2Bitmap_clearToZero(bitmap);
        if mmr != 0 {
            self.JBIG2MMRDecoder_reset(self.external.c.memory.get(this.mmrDecoder()));
            if w > 2147483644 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Bad width in JBIG2 generic bitmap"), &[]);
                w = -4;
            }
            codingLine = self.gmallocn(w + 1, 4).cast::<i32>();
            refLine = self.gmallocn(w + 3, 4).cast::<i32>();
            self.external.c.memory.set(codingLine, w);
            y = 0;
            while y < h {
                i = 0;
                while self.external.c.memory.get(codingLine.at(i)) < w {
                    self.external.c.memory.set(refLine.at(i), self.external.c.memory.get(codingLine.at(i)));
                    i += 1;
                }
                let old = i;
                i += 1;
                self.external.c.memory.set(refLine.at(old), w);
                let old_2 = i;
                i += 1;
                self.external.c.memory.set(refLine.at(old_2), w);
                self.external.c.memory.set(refLine.at(i), w);
                self.external.c.memory.set(codingLine, 0);
                self.external.c.memory.set(a0i, 0);
                b1i = 0;
                blackPixels = 0;
                while self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                    code1 = self.JBIG2MMRDecoder_get2DCode(self.external.c.memory.get(this.mmrDecoder()));
                    match code1 {
                        0 => {
                            self.JBIG2Stream_mmrAddPixels(this, self.external.c.memory.get(refLine.at(b1i + 1)), blackPixels, codingLine, a0i, w);
                            if self.external.c.memory.get(refLine.at(b1i + 1)) < w {
                                b1i += 2;
                            }
                        }
                        1 => {
                            code2 = 0;
                            code1 = code2;
                            if blackPixels != 0 {
                                loop {
                                    code3 = self.JBIG2MMRDecoder_getBlackCode(self.external.c.memory.get(this.mmrDecoder()));
                                    code1 += code3;
                                    if !(code3 >= 64) {
                                        break;
                                    }
                                }
                                loop {
                                    code3 = self.JBIG2MMRDecoder_getWhiteCode(self.external.c.memory.get(this.mmrDecoder()));
                                    code2 += code3;
                                    if !(code3 >= 64) {
                                        break;
                                    }
                                }
                            } else {
                                loop {
                                    code3 = self.JBIG2MMRDecoder_getWhiteCode(self.external.c.memory.get(this.mmrDecoder()));
                                    code1 += code3;
                                    if !(code3 >= 64) {
                                        break;
                                    }
                                }
                                loop {
                                    code3 = self.JBIG2MMRDecoder_getBlackCode(self.external.c.memory.get(this.mmrDecoder()));
                                    code2 += code3;
                                    if !(code3 >= 64) {
                                        break;
                                    }
                                }
                            }
                            self.JBIG2Stream_mmrAddPixels(this, self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) + code1, blackPixels, codingLine, a0i, w);
                            if self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                                self.JBIG2Stream_mmrAddPixels(this, self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) + code2, blackPixels ^ 1, codingLine, a0i, w);
                            }
                            while self.external.c.memory.get(refLine.at(b1i)) <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) && self.external.c.memory.get(refLine.at(b1i)) < w {
                                b1i += 2;
                            }
                        }
                        7 => {
                            self.JBIG2Stream_mmrAddPixels(this, self.external.c.memory.get(refLine.at(b1i)) + 3, blackPixels, codingLine, a0i, w);
                            blackPixels ^= 1;
                            if self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                                b1i += 1;
                                while self.external.c.memory.get(refLine.at(b1i)) <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) && self.external.c.memory.get(refLine.at(b1i)) < w {
                                    b1i += 2;
                                }
                            }
                        }
                        5 => {
                            self.JBIG2Stream_mmrAddPixels(this, self.external.c.memory.get(refLine.at(b1i)) + 2, blackPixels, codingLine, a0i, w);
                            blackPixels ^= 1;
                            if self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                                b1i += 1;
                                while self.external.c.memory.get(refLine.at(b1i)) <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) && self.external.c.memory.get(refLine.at(b1i)) < w {
                                    b1i += 2;
                                }
                            }
                        }
                        3 => {
                            self.JBIG2Stream_mmrAddPixels(this, self.external.c.memory.get(refLine.at(b1i)) + 1, blackPixels, codingLine, a0i, w);
                            blackPixels ^= 1;
                            if self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                                b1i += 1;
                                while self.external.c.memory.get(refLine.at(b1i)) <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) && self.external.c.memory.get(refLine.at(b1i)) < w {
                                    b1i += 2;
                                }
                            }
                        }
                        2 => {
                            self.JBIG2Stream_mmrAddPixels(this, self.external.c.memory.get(refLine.at(b1i)), blackPixels, codingLine, a0i, w);
                            blackPixels ^= 1;
                            if self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                                b1i += 1;
                                while self.external.c.memory.get(refLine.at(b1i)) <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) && self.external.c.memory.get(refLine.at(b1i)) < w {
                                    b1i += 2;
                                }
                            }
                        }
                        8 => {
                            self.JBIG2Stream_mmrAddPixelsNeg(this, self.external.c.memory.get(refLine.at(b1i)) - 3, blackPixels, codingLine, a0i, w);
                            blackPixels ^= 1;
                            if self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                                if b1i > 0 {
                                    b1i -= 1;
                                } else {
                                    b1i += 1;
                                }
                                while self.external.c.memory.get(refLine.at(b1i)) <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) && self.external.c.memory.get(refLine.at(b1i)) < w {
                                    b1i += 2;
                                }
                            }
                        }
                        6 => {
                            self.JBIG2Stream_mmrAddPixelsNeg(this, self.external.c.memory.get(refLine.at(b1i)) - 2, blackPixels, codingLine, a0i, w);
                            blackPixels ^= 1;
                            if self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                                if b1i > 0 {
                                    b1i -= 1;
                                } else {
                                    b1i += 1;
                                }
                                while self.external.c.memory.get(refLine.at(b1i)) <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) && self.external.c.memory.get(refLine.at(b1i)) < w {
                                    b1i += 2;
                                }
                            }
                        }
                        4 => {
                            self.JBIG2Stream_mmrAddPixelsNeg(this, self.external.c.memory.get(refLine.at(b1i)) - 1, blackPixels, codingLine, a0i, w);
                            blackPixels ^= 1;
                            if self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) < w {
                                if b1i > 0 {
                                    b1i -= 1;
                                } else {
                                    b1i += 1;
                                }
                                while self.external.c.memory.get(refLine.at(b1i)) <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) && self.external.c.memory.get(refLine.at(b1i)) < w {
                                    b1i += 2;
                                }
                            }
                        }
                        -1 => {
                            self.JBIG2Stream_mmrAddPixels(this, w, 0, codingLine, a0i, w);
                        }
                        _ => {
                            let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_2, c!(b"Illegal code in JBIG2 MMR bitmap data"), &[]);
                            self.JBIG2Stream_mmrAddPixels(this, w, 0, codingLine, a0i, w);
                        }
                    }
                }
                i = 0;
                while true {
                    if self.external.c.memory.get(codingLine.at(i)) >= w {
                        break;
                    }
                    x = self.external.c.memory.get(codingLine.at(i));
                    while x < self.external.c.memory.get(codingLine.at(i + 1)) {
                        self.JBIG2Bitmap_setPixel(bitmap, x, y);
                        x += 1;
                    }
                    if self.external.c.memory.get(codingLine.at(i + 1)) >= w {
                        break;
                    }
                    i += 2;
                }
                y += 1;
            }
            if mmrDataLength >= 0 {
                self.JBIG2MMRDecoder_skipTo(self.external.c.memory.get(this.mmrDecoder()), mmrDataLength as u32);
            } else if self.JBIG2MMRDecoder_get24Bits(self.external.c.memory.get(this.mmrDecoder())) != 4097 {
                let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_3, c!(b"Missing EOFB in JBIG2 MMR bitmap data"), &[]);
            }
            self.gfree(refLine.cast::<Void>());
            self.gfree(codingLine.cast::<Void>());
        } else {
            ltpCX = 0;
            if tpgdOn != 0 {
                match templ {
                    0 => {
                        ltpCX = 14675;
                    }
                    1 => {
                        ltpCX = 1946;
                    }
                    2 => {
                        ltpCX = 227;
                    }
                    3 => {
                        ltpCX = 395;
                    }
                    _ => {}
                }
            }
            ltp = 0;
            cx2 = 0;
            cx1 = cx2;
            cx0 = cx1;
            cx = cx0;
            y = 0;
            while y < h {
                'step: {
                    if tpgdOn != 0 {
                        if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), ltpCX, self.external.c.memory.get(this.genericRegionStats())) != 0 {
                            ltp = i32::from(ltp == 0);
                        }
                        if ltp != 0 {
                            if y > 0 {
                                self.JBIG2Bitmap_duplicateRow(bitmap, y, y - 1);
                            }
                            break 'step;
                        }
                    }
                    match templ {
                        0 => {
                            let value_4 = self.JBIG2Bitmap_getDataPtr(bitmap);
                            let value_5 = y * self.JBIG2Bitmap_getLineSize(bitmap);
                            pp = value_4.at(value_5);
                            p2 = pp;
                            let old_3 = p2;
                            p2 = old_3.at(1);
                            buf2 = ((self.external.c.memory.get(old_3) as i32) << 8) as u32;
                            if y >= 1 {
                                let value_6 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                let value_7 = (y - 1) * self.JBIG2Bitmap_getLineSize(bitmap);
                                p1 = value_6.at(value_7);
                                let old_4 = p1;
                                p1 = old_4.at(1);
                                buf1 = ((self.external.c.memory.get(old_4) as i32) << 8) as u32;
                                if y >= 2 {
                                    let value_8 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_9 = (y - 2) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    p0 = value_8.at(value_9);
                                    let old_5 = p0;
                                    p0 = old_5.at(1);
                                    buf0 = ((self.external.c.memory.get(old_5) as i32) << 8) as u32;
                                } else {
                                    p0 = Ptr::null();
                                    buf0 = 0;
                                }
                            } else {
                                p0 = Ptr::null();
                                p1 = p0;
                                buf0 = 0;
                                buf1 = buf0;
                            }
                            if self.external.c.memory.get(atx) >= -8 && self.external.c.memory.get(atx) <= 8 && self.external.c.memory.get(atx.at(1)) >= -8 && self.external.c.memory.get(atx.at(1)) <= 8 && self.external.c.memory.get(atx.at(2)) >= -8 && self.external.c.memory.get(atx.at(2)) <= 8 && self.external.c.memory.get(atx.at(3)) >= -8 && self.external.c.memory.get(atx.at(3)) <= 8 {
                                if self.external.c.memory.get(aty) <= 0 && y + self.external.c.memory.get(aty) >= 0 {
                                    let value_10 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_11 = (y + self.external.c.memory.get(aty)) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    atP0 = value_10.at(value_11);
                                    let old_6 = atP0;
                                    atP0 = old_6.at(1);
                                    atBuf0 = ((self.external.c.memory.get(old_6) as i32) << 8) as u32;
                                } else {
                                    atP0 = Ptr::null();
                                    atBuf0 = 0;
                                }
                                atShift0 = 15 - self.external.c.memory.get(atx);
                                if self.external.c.memory.get(aty.at(1)) <= 0 && y + self.external.c.memory.get(aty.at(1)) >= 0 {
                                    let value_12 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_13 = (y + self.external.c.memory.get(aty.at(1))) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    atP1 = value_12.at(value_13);
                                    let old_7 = atP1;
                                    atP1 = old_7.at(1);
                                    atBuf1 = ((self.external.c.memory.get(old_7) as i32) << 8) as u32;
                                } else {
                                    atP1 = Ptr::null();
                                    atBuf1 = 0;
                                }
                                atShift1 = 15 - self.external.c.memory.get(atx.at(1));
                                if self.external.c.memory.get(aty.at(2)) <= 0 && y + self.external.c.memory.get(aty.at(2)) >= 0 {
                                    let value_14 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_15 = (y + self.external.c.memory.get(aty.at(2))) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    atP2 = value_14.at(value_15);
                                    let old_8 = atP2;
                                    atP2 = old_8.at(1);
                                    atBuf2 = ((self.external.c.memory.get(old_8) as i32) << 8) as u32;
                                } else {
                                    atP2 = Ptr::null();
                                    atBuf2 = 0;
                                }
                                atShift2 = 15 - self.external.c.memory.get(atx.at(2));
                                if self.external.c.memory.get(aty.at(3)) <= 0 && y + self.external.c.memory.get(aty.at(3)) >= 0 {
                                    let value_16 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_17 = (y + self.external.c.memory.get(aty.at(3))) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    atP3 = value_16.at(value_17);
                                    let old_9 = atP3;
                                    atP3 = old_9.at(1);
                                    atBuf3 = ((self.external.c.memory.get(old_9) as i32) << 8) as u32;
                                } else {
                                    atP3 = Ptr::null();
                                    atBuf3 = 0;
                                }
                                atShift3 = 15 - self.external.c.memory.get(atx.at(3));
                                x0 = 0;
                                x = 0;
                                while x0 < w {
                                    if x0 + 8 < w {
                                        if !p0.is_null() {
                                            let old_10 = p0;
                                            p0 = old_10.at(1);
                                            buf0 |= self.external.c.memory.get(old_10) as u32;
                                        }
                                        if !p1.is_null() {
                                            let old_11 = p1;
                                            p1 = old_11.at(1);
                                            buf1 |= self.external.c.memory.get(old_11) as u32;
                                        }
                                        let old_12 = p2;
                                        p2 = old_12.at(1);
                                        buf2 |= self.external.c.memory.get(old_12) as u32;
                                        if !atP0.is_null() {
                                            let old_13 = atP0;
                                            atP0 = old_13.at(1);
                                            atBuf0 |= self.external.c.memory.get(old_13) as u32;
                                        }
                                        if !atP1.is_null() {
                                            let old_14 = atP1;
                                            atP1 = old_14.at(1);
                                            atBuf1 |= self.external.c.memory.get(old_14) as u32;
                                        }
                                        if !atP2.is_null() {
                                            let old_15 = atP2;
                                            atP2 = old_15.at(1);
                                            atBuf2 |= self.external.c.memory.get(old_15) as u32;
                                        }
                                        if !atP3.is_null() {
                                            let old_16 = atP3;
                                            atP3 = old_16.at(1);
                                            atBuf3 |= self.external.c.memory.get(old_16) as u32;
                                        }
                                    }
                                    x1 = 0;
                                    mask = 128;
                                    while x1 < 8 && x < w {
                                        cx0 = buf0 >> 14 & 7;
                                        cx1 = buf1 >> 13 & 31;
                                        cx2 = buf2 >> 16 & 15;
                                        cx = cx0 << 13 | cx1 << 8 | cx2 << 4 | (atBuf0 >> atShift0 & 1) << 3 | (atBuf1 >> atShift1 & 1) << 2 | (atBuf2 >> atShift2 & 1) << 1 | atBuf3 >> atShift3 & 1;
                                        if !(useSkip != 0 && self.JBIG2Bitmap_getPixel(skip, x, y) != 0) {
                                            pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.genericRegionStats()));
                                            if pix != 0 {
                                                self.external.c.memory.set(pp, (self.external.c.memory.get(pp) as i32 | mask as i32) as u8);
                                                buf2 |= 32768;
                                                if self.external.c.memory.get(aty) == 0 {
                                                    atBuf0 |= 32768;
                                                }
                                                if self.external.c.memory.get(aty.at(1)) == 0 {
                                                    atBuf1 |= 32768;
                                                }
                                                if self.external.c.memory.get(aty.at(2)) == 0 {
                                                    atBuf2 |= 32768;
                                                }
                                                if self.external.c.memory.get(aty.at(3)) == 0 {
                                                    atBuf3 |= 32768;
                                                }
                                            }
                                        }
                                        buf0 <<= 1;
                                        buf1 <<= 1;
                                        buf2 <<= 1;
                                        atBuf0 <<= 1;
                                        atBuf1 <<= 1;
                                        atBuf2 <<= 1;
                                        atBuf3 <<= 1;
                                        x1 += 1;
                                        x += 1;
                                        mask = (mask as i32 >> 1) as u8;
                                    }
                                    x0 += 8;
                                    pp = pp.at(1);
                                }
                            } else {
                                x0 = 0;
                                x = 0;
                                while x0 < w {
                                    if x0 + 8 < w {
                                        if !p0.is_null() {
                                            let old_17 = p0;
                                            p0 = old_17.at(1);
                                            buf0 |= self.external.c.memory.get(old_17) as u32;
                                        }
                                        if !p1.is_null() {
                                            let old_18 = p1;
                                            p1 = old_18.at(1);
                                            buf1 |= self.external.c.memory.get(old_18) as u32;
                                        }
                                        let old_19 = p2;
                                        p2 = old_19.at(1);
                                        buf2 |= self.external.c.memory.get(old_19) as u32;
                                    }
                                    x1 = 0;
                                    mask = 128;
                                    while x1 < 8 && x < w {
                                        cx0 = buf0 >> 14 & 7;
                                        cx1 = buf1 >> 13 & 31;
                                        cx2 = buf2 >> 16 & 15;
                                        cx = cx0 << 13 | cx1 << 8 | cx2 << 4 | (self.JBIG2Bitmap_getPixel(bitmap, x + self.external.c.memory.get(atx), y + self.external.c.memory.get(aty)) << 3) as u32 | (self.JBIG2Bitmap_getPixel(bitmap, x + self.external.c.memory.get(atx.at(1)), y + self.external.c.memory.get(aty.at(1))) << 2) as u32 | (self.JBIG2Bitmap_getPixel(bitmap, x + self.external.c.memory.get(atx.at(2)), y + self.external.c.memory.get(aty.at(2))) << 1) as u32 | self.JBIG2Bitmap_getPixel(bitmap, x + self.external.c.memory.get(atx.at(3)), y + self.external.c.memory.get(aty.at(3))) as u32;
                                        if !(useSkip != 0 && self.JBIG2Bitmap_getPixel(skip, x, y) != 0) {
                                            pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.genericRegionStats()));
                                            if pix != 0 {
                                                self.external.c.memory.set(pp, (self.external.c.memory.get(pp) as i32 | mask as i32) as u8);
                                                buf2 |= 32768;
                                            }
                                        }
                                        buf0 <<= 1;
                                        buf1 <<= 1;
                                        buf2 <<= 1;
                                        x1 += 1;
                                        x += 1;
                                        mask = (mask as i32 >> 1) as u8;
                                    }
                                    x0 += 8;
                                    pp = pp.at(1);
                                }
                            }
                        }
                        1 => {
                            let value_18 = self.JBIG2Bitmap_getDataPtr(bitmap);
                            let value_19 = y * self.JBIG2Bitmap_getLineSize(bitmap);
                            pp = value_18.at(value_19);
                            p2 = pp;
                            let old_20 = p2;
                            p2 = old_20.at(1);
                            buf2 = ((self.external.c.memory.get(old_20) as i32) << 8) as u32;
                            if y >= 1 {
                                let value_20 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                let value_21 = (y - 1) * self.JBIG2Bitmap_getLineSize(bitmap);
                                p1 = value_20.at(value_21);
                                let old_21 = p1;
                                p1 = old_21.at(1);
                                buf1 = ((self.external.c.memory.get(old_21) as i32) << 8) as u32;
                                if y >= 2 {
                                    let value_22 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_23 = (y - 2) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    p0 = value_22.at(value_23);
                                    let old_22 = p0;
                                    p0 = old_22.at(1);
                                    buf0 = ((self.external.c.memory.get(old_22) as i32) << 8) as u32;
                                } else {
                                    p0 = Ptr::null();
                                    buf0 = 0;
                                }
                            } else {
                                p0 = Ptr::null();
                                p1 = p0;
                                buf0 = 0;
                                buf1 = buf0;
                            }
                            if self.external.c.memory.get(atx) >= -8 && self.external.c.memory.get(atx) <= 8 {
                                if self.external.c.memory.get(aty) <= 0 && y + self.external.c.memory.get(aty) >= 0 {
                                    let value_24 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_25 = (y + self.external.c.memory.get(aty)) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    atP0 = value_24.at(value_25);
                                    let old_23 = atP0;
                                    atP0 = old_23.at(1);
                                    atBuf0 = ((self.external.c.memory.get(old_23) as i32) << 8) as u32;
                                } else {
                                    atP0 = Ptr::null();
                                    atBuf0 = 0;
                                }
                                atShift0 = 15 - self.external.c.memory.get(atx);
                                x0 = 0;
                                x = 0;
                                while x0 < w {
                                    if x0 + 8 < w {
                                        if !p0.is_null() {
                                            let old_24 = p0;
                                            p0 = old_24.at(1);
                                            buf0 |= self.external.c.memory.get(old_24) as u32;
                                        }
                                        if !p1.is_null() {
                                            let old_25 = p1;
                                            p1 = old_25.at(1);
                                            buf1 |= self.external.c.memory.get(old_25) as u32;
                                        }
                                        let old_26 = p2;
                                        p2 = old_26.at(1);
                                        buf2 |= self.external.c.memory.get(old_26) as u32;
                                        if !atP0.is_null() {
                                            let old_27 = atP0;
                                            atP0 = old_27.at(1);
                                            atBuf0 |= self.external.c.memory.get(old_27) as u32;
                                        }
                                    }
                                    x1 = 0;
                                    mask = 128;
                                    while x1 < 8 && x < w {
                                        cx0 = buf0 >> 13 & 15;
                                        cx1 = buf1 >> 13 & 31;
                                        cx2 = buf2 >> 16 & 7;
                                        cx = cx0 << 9 | cx1 << 4 | cx2 << 1 | atBuf0 >> atShift0 & 1;
                                        if !(useSkip != 0 && self.JBIG2Bitmap_getPixel(skip, x, y) != 0) {
                                            pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.genericRegionStats()));
                                            if pix != 0 {
                                                self.external.c.memory.set(pp, (self.external.c.memory.get(pp) as i32 | mask as i32) as u8);
                                                buf2 |= 32768;
                                                if self.external.c.memory.get(aty) == 0 {
                                                    atBuf0 |= 32768;
                                                }
                                            }
                                        }
                                        buf0 <<= 1;
                                        buf1 <<= 1;
                                        buf2 <<= 1;
                                        atBuf0 <<= 1;
                                        x1 += 1;
                                        x += 1;
                                        mask = (mask as i32 >> 1) as u8;
                                    }
                                    x0 += 8;
                                    pp = pp.at(1);
                                }
                            } else {
                                x0 = 0;
                                x = 0;
                                while x0 < w {
                                    if x0 + 8 < w {
                                        if !p0.is_null() {
                                            let old_28 = p0;
                                            p0 = old_28.at(1);
                                            buf0 |= self.external.c.memory.get(old_28) as u32;
                                        }
                                        if !p1.is_null() {
                                            let old_29 = p1;
                                            p1 = old_29.at(1);
                                            buf1 |= self.external.c.memory.get(old_29) as u32;
                                        }
                                        let old_30 = p2;
                                        p2 = old_30.at(1);
                                        buf2 |= self.external.c.memory.get(old_30) as u32;
                                    }
                                    x1 = 0;
                                    mask = 128;
                                    while x1 < 8 && x < w {
                                        cx0 = buf0 >> 13 & 15;
                                        cx1 = buf1 >> 13 & 31;
                                        cx2 = buf2 >> 16 & 7;
                                        cx = cx0 << 9 | cx1 << 4 | cx2 << 1 | self.JBIG2Bitmap_getPixel(bitmap, x + self.external.c.memory.get(atx), y + self.external.c.memory.get(aty)) as u32;
                                        if !(useSkip != 0 && self.JBIG2Bitmap_getPixel(skip, x, y) != 0) {
                                            pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.genericRegionStats()));
                                            if pix != 0 {
                                                self.external.c.memory.set(pp, (self.external.c.memory.get(pp) as i32 | mask as i32) as u8);
                                                buf2 |= 32768;
                                            }
                                        }
                                        buf0 <<= 1;
                                        buf1 <<= 1;
                                        buf2 <<= 1;
                                        x1 += 1;
                                        x += 1;
                                        mask = (mask as i32 >> 1) as u8;
                                    }
                                    x0 += 8;
                                    pp = pp.at(1);
                                }
                            }
                        }
                        2 => {
                            let value_26 = self.JBIG2Bitmap_getDataPtr(bitmap);
                            let value_27 = y * self.JBIG2Bitmap_getLineSize(bitmap);
                            pp = value_26.at(value_27);
                            p2 = pp;
                            let old_31 = p2;
                            p2 = old_31.at(1);
                            buf2 = ((self.external.c.memory.get(old_31) as i32) << 8) as u32;
                            if y >= 1 {
                                let value_28 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                let value_29 = (y - 1) * self.JBIG2Bitmap_getLineSize(bitmap);
                                p1 = value_28.at(value_29);
                                let old_32 = p1;
                                p1 = old_32.at(1);
                                buf1 = ((self.external.c.memory.get(old_32) as i32) << 8) as u32;
                                if y >= 2 {
                                    let value_30 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_31 = (y - 2) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    p0 = value_30.at(value_31);
                                    let old_33 = p0;
                                    p0 = old_33.at(1);
                                    buf0 = ((self.external.c.memory.get(old_33) as i32) << 8) as u32;
                                } else {
                                    p0 = Ptr::null();
                                    buf0 = 0;
                                }
                            } else {
                                p0 = Ptr::null();
                                p1 = p0;
                                buf0 = 0;
                                buf1 = buf0;
                            }
                            if self.external.c.memory.get(atx) >= -8 && self.external.c.memory.get(atx) <= 8 {
                                if self.external.c.memory.get(aty) <= 0 && y + self.external.c.memory.get(aty) >= 0 {
                                    let value_32 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_33 = (y + self.external.c.memory.get(aty)) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    atP0 = value_32.at(value_33);
                                    let old_34 = atP0;
                                    atP0 = old_34.at(1);
                                    atBuf0 = ((self.external.c.memory.get(old_34) as i32) << 8) as u32;
                                } else {
                                    atP0 = Ptr::null();
                                    atBuf0 = 0;
                                }
                                atShift0 = 15 - self.external.c.memory.get(atx);
                                x0 = 0;
                                x = 0;
                                while x0 < w {
                                    if x0 + 8 < w {
                                        if !p0.is_null() {
                                            let old_35 = p0;
                                            p0 = old_35.at(1);
                                            buf0 |= self.external.c.memory.get(old_35) as u32;
                                        }
                                        if !p1.is_null() {
                                            let old_36 = p1;
                                            p1 = old_36.at(1);
                                            buf1 |= self.external.c.memory.get(old_36) as u32;
                                        }
                                        let old_37 = p2;
                                        p2 = old_37.at(1);
                                        buf2 |= self.external.c.memory.get(old_37) as u32;
                                        if !atP0.is_null() {
                                            let old_38 = atP0;
                                            atP0 = old_38.at(1);
                                            atBuf0 |= self.external.c.memory.get(old_38) as u32;
                                        }
                                    }
                                    x1 = 0;
                                    mask = 128;
                                    while x1 < 8 && x < w {
                                        cx0 = buf0 >> 14 & 7;
                                        cx1 = buf1 >> 14 & 15;
                                        cx2 = buf2 >> 16 & 3;
                                        cx = cx0 << 7 | cx1 << 3 | cx2 << 1 | atBuf0 >> atShift0 & 1;
                                        if !(useSkip != 0 && self.JBIG2Bitmap_getPixel(skip, x, y) != 0) {
                                            pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.genericRegionStats()));
                                            if pix != 0 {
                                                self.external.c.memory.set(pp, (self.external.c.memory.get(pp) as i32 | mask as i32) as u8);
                                                buf2 |= 32768;
                                                if self.external.c.memory.get(aty) == 0 {
                                                    atBuf0 |= 32768;
                                                }
                                            }
                                        }
                                        buf0 <<= 1;
                                        buf1 <<= 1;
                                        buf2 <<= 1;
                                        atBuf0 <<= 1;
                                        x1 += 1;
                                        x += 1;
                                        mask = (mask as i32 >> 1) as u8;
                                    }
                                    x0 += 8;
                                    pp = pp.at(1);
                                }
                            } else {
                                x0 = 0;
                                x = 0;
                                while x0 < w {
                                    if x0 + 8 < w {
                                        if !p0.is_null() {
                                            let old_39 = p0;
                                            p0 = old_39.at(1);
                                            buf0 |= self.external.c.memory.get(old_39) as u32;
                                        }
                                        if !p1.is_null() {
                                            let old_40 = p1;
                                            p1 = old_40.at(1);
                                            buf1 |= self.external.c.memory.get(old_40) as u32;
                                        }
                                        let old_41 = p2;
                                        p2 = old_41.at(1);
                                        buf2 |= self.external.c.memory.get(old_41) as u32;
                                    }
                                    x1 = 0;
                                    mask = 128;
                                    while x1 < 8 && x < w {
                                        cx0 = buf0 >> 14 & 7;
                                        cx1 = buf1 >> 14 & 15;
                                        cx2 = buf2 >> 16 & 3;
                                        cx = cx0 << 7 | cx1 << 3 | cx2 << 1 | self.JBIG2Bitmap_getPixel(bitmap, x + self.external.c.memory.get(atx), y + self.external.c.memory.get(aty)) as u32;
                                        if !(useSkip != 0 && self.JBIG2Bitmap_getPixel(skip, x, y) != 0) {
                                            pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.genericRegionStats()));
                                            if pix != 0 {
                                                self.external.c.memory.set(pp, (self.external.c.memory.get(pp) as i32 | mask as i32) as u8);
                                                buf2 |= 32768;
                                            }
                                        }
                                        buf0 <<= 1;
                                        buf1 <<= 1;
                                        buf2 <<= 1;
                                        x1 += 1;
                                        x += 1;
                                        mask = (mask as i32 >> 1) as u8;
                                    }
                                    x0 += 8;
                                    pp = pp.at(1);
                                }
                            }
                        }
                        3 => {
                            let value_34 = self.JBIG2Bitmap_getDataPtr(bitmap);
                            let value_35 = y * self.JBIG2Bitmap_getLineSize(bitmap);
                            pp = value_34.at(value_35);
                            p2 = pp;
                            let old_42 = p2;
                            p2 = old_42.at(1);
                            buf2 = ((self.external.c.memory.get(old_42) as i32) << 8) as u32;
                            if y >= 1 {
                                let value_36 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                let value_37 = (y - 1) * self.JBIG2Bitmap_getLineSize(bitmap);
                                p1 = value_36.at(value_37);
                                let old_43 = p1;
                                p1 = old_43.at(1);
                                buf1 = ((self.external.c.memory.get(old_43) as i32) << 8) as u32;
                            } else {
                                p1 = Ptr::null();
                                buf1 = 0;
                            }
                            if self.external.c.memory.get(atx) >= -8 && self.external.c.memory.get(atx) <= 8 {
                                if self.external.c.memory.get(aty) <= 0 && y + self.external.c.memory.get(aty) >= 0 {
                                    let value_38 = self.JBIG2Bitmap_getDataPtr(bitmap);
                                    let value_39 = (y + self.external.c.memory.get(aty)) * self.JBIG2Bitmap_getLineSize(bitmap);
                                    atP0 = value_38.at(value_39);
                                    let old_44 = atP0;
                                    atP0 = old_44.at(1);
                                    atBuf0 = ((self.external.c.memory.get(old_44) as i32) << 8) as u32;
                                } else {
                                    atP0 = Ptr::null();
                                    atBuf0 = 0;
                                }
                                atShift0 = 15 - self.external.c.memory.get(atx);
                                x0 = 0;
                                x = 0;
                                while x0 < w {
                                    if x0 + 8 < w {
                                        if !p1.is_null() {
                                            let old_45 = p1;
                                            p1 = old_45.at(1);
                                            buf1 |= self.external.c.memory.get(old_45) as u32;
                                        }
                                        let old_46 = p2;
                                        p2 = old_46.at(1);
                                        buf2 |= self.external.c.memory.get(old_46) as u32;
                                        if !atP0.is_null() {
                                            let old_47 = atP0;
                                            atP0 = old_47.at(1);
                                            atBuf0 |= self.external.c.memory.get(old_47) as u32;
                                        }
                                    }
                                    x1 = 0;
                                    mask = 128;
                                    while x1 < 8 && x < w {
                                        cx1 = buf1 >> 14 & 31;
                                        cx2 = buf2 >> 16 & 15;
                                        cx = cx1 << 5 | cx2 << 1 | atBuf0 >> atShift0 & 1;
                                        if !(useSkip != 0 && self.JBIG2Bitmap_getPixel(skip, x, y) != 0) {
                                            pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.genericRegionStats()));
                                            if pix != 0 {
                                                self.external.c.memory.set(pp, (self.external.c.memory.get(pp) as i32 | mask as i32) as u8);
                                                buf2 |= 32768;
                                                if self.external.c.memory.get(aty) == 0 {
                                                    atBuf0 |= 32768;
                                                }
                                            }
                                        }
                                        buf1 <<= 1;
                                        buf2 <<= 1;
                                        atBuf0 <<= 1;
                                        x1 += 1;
                                        x += 1;
                                        mask = (mask as i32 >> 1) as u8;
                                    }
                                    x0 += 8;
                                    pp = pp.at(1);
                                }
                            } else {
                                x0 = 0;
                                x = 0;
                                while x0 < w {
                                    if x0 + 8 < w {
                                        if !p1.is_null() {
                                            let old_48 = p1;
                                            p1 = old_48.at(1);
                                            buf1 |= self.external.c.memory.get(old_48) as u32;
                                        }
                                        let old_49 = p2;
                                        p2 = old_49.at(1);
                                        buf2 |= self.external.c.memory.get(old_49) as u32;
                                    }
                                    x1 = 0;
                                    mask = 128;
                                    while x1 < 8 && x < w {
                                        cx1 = buf1 >> 14 & 31;
                                        cx2 = buf2 >> 16 & 15;
                                        cx = cx1 << 5 | cx2 << 1 | self.JBIG2Bitmap_getPixel(bitmap, x + self.external.c.memory.get(atx), y + self.external.c.memory.get(aty)) as u32;
                                        if !(useSkip != 0 && self.JBIG2Bitmap_getPixel(skip, x, y) != 0) {
                                            pix = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(this.arithDecoder()), cx, self.external.c.memory.get(this.genericRegionStats()));
                                            if pix != 0 {
                                                self.external.c.memory.set(pp, (self.external.c.memory.get(pp) as i32 | mask as i32) as u8);
                                                buf2 |= 32768;
                                            }
                                        }
                                        buf1 <<= 1;
                                        buf2 <<= 1;
                                        x1 += 1;
                                        x += 1;
                                        mask = (mask as i32 >> 1) as u8;
                                    }
                                    x0 += 8;
                                    pp = pp.at(1);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                y += 1;
            }
        }
        let result = bitmap;
        self.external.c.memory.leave(frame);
        result
    }

    fn JBIG2Bitmap_drop(&mut self, this: Ptr<JBIG2Bitmap>) {
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 89);
        self.gfree(self.external.c.memory.get(this.data()).cast::<Void>());
        self.JBIG2Segment_drop(this.cast::<JBIG2Segment>());
    }

    fn JBIG2Bitmap_getType(&mut self, this: Ptr<JBIG2Bitmap>) -> u32 {
        0
    }

    fn JBIG2Bitmap_new(&mut self, segNumA: u32, wA: i32, hA: i32) -> Ptr<JBIG2Bitmap> {
        let made: Ptr<JBIG2Bitmap> = self.external.c.memory.malloc(32).cast::<JBIG2Bitmap>();
        self.JBIG2Bitmap_init(made, segNumA, wA, hA);
        made
    }

    fn JBIG2Bitmap_getSlice(&mut self, this: Ptr<JBIG2Bitmap>, x: u32, y: u32, wA: u32, hA: u32) -> Ptr<JBIG2Bitmap> {
        let mut slice: Ptr<JBIG2Bitmap> = Ptr::null();
        let mut xx: u32 = 0;
        let mut yy: u32 = 0;
        slice = self.JBIG2Bitmap_new(0, wA as i32, hA as i32);
        self.JBIG2Bitmap_clearToZero(slice);
        yy = 0;
        while yy < hA {
            xx = 0;
            while xx < wA {
                if self.JBIG2Bitmap_getPixel(this, x.wrapping_add(xx) as i32, y.wrapping_add(yy) as i32) != 0 {
                    self.JBIG2Bitmap_setPixel(slice, xx as i32, yy as i32);
                }
                xx = xx.wrapping_add(1);
            }
            yy = yy.wrapping_add(1);
        }
        slice
    }

    fn JBIG2SymbolDict_drop(&mut self, this: Ptr<JBIG2SymbolDict>) {
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 91);
        let mut i: u32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.size()) {
            if !self.external.c.memory.get(self.external.c.memory.get(this.bitmaps()).at(i)).is_null() {
                self.JBIG2Bitmap_delete(self.external.c.memory.get(self.external.c.memory.get(this.bitmaps()).at(i)));
            }
            i = i.wrapping_add(1);
        }
        self.gfree(self.external.c.memory.get(this.bitmaps()).cast::<Void>());
        if !self.external.c.memory.get(this.genericRegionStats()).is_null() {
            self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.genericRegionStats()));
        }
        if !self.external.c.memory.get(this.refinementRegionStats()).is_null() {
            self.JArithmeticDecoderStats_delete(self.external.c.memory.get(this.refinementRegionStats()));
        }
        self.JBIG2Segment_drop(this.cast::<JBIG2Segment>());
    }

    fn JBIG2SymbolDict_getType(&mut self, this: Ptr<JBIG2SymbolDict>) -> u32 {
        1
    }

    fn JBIG2SymbolDict_new(&mut self, segNumA: u32, sizeA: u32) -> Ptr<JBIG2SymbolDict> {
        let made: Ptr<JBIG2SymbolDict> = self.external.c.memory.malloc(40).cast::<JBIG2SymbolDict>();
        self.JBIG2SymbolDict_init(made, segNumA, sizeA);
        made
    }

    fn JBIG2SymbolDict_delete(&mut self, object: Ptr<JBIG2SymbolDict>) {
        if !object.is_null() {
            self.JBIG2Segment_drop_virtual(object.cast::<JBIG2Segment>());
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    fn JBIG2Bitmap_copy(&mut self, this: Ptr<JBIG2Bitmap>) -> Ptr<JBIG2Bitmap> {
        self.JBIG2Bitmap_new_2(0, this)
    }

    fn JBIG2SymbolDict_setBitmap(&mut self, this: Ptr<JBIG2SymbolDict>, idx: u32, bitmap: Ptr<JBIG2Bitmap>) {
        self.external.c.memory.set(self.external.c.memory.get(this.bitmaps()).at(idx), bitmap);
    }

    fn JBIG2SymbolDict_setGenericRegionStats(&mut self, this: Ptr<JBIG2SymbolDict>, stats: Ptr<JArithmeticDecoderStats>) {
        self.external.c.memory.set(this.genericRegionStats(), stats);
    }

    fn JBIG2SymbolDict_setRefinementRegionStats(&mut self, this: Ptr<JBIG2SymbolDict>, stats: Ptr<JArithmeticDecoderStats>) {
        self.external.c.memory.set(this.refinementRegionStats(), stats);
    }

    fn JBIG2HuffmanDecoder_buildTable(&mut self, this: Ptr<JBIG2HuffmanDecoder>, table: Ptr<JBIG2HuffmanTable>, len: u32) {
        let frame = self.external.c.memory.enter();
        let tab = self.external.c.memory.local::<JBIG2HuffmanTable>(1);
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut k: u32 = 0;
        let mut prefix: u32 = 0;
        i = 0;
        'repeat: while i < len {
            j = i;
            while j < len && self.external.c.memory.get(table.at(j).prefixLen()) == 0 {
                j = j.wrapping_add(1);
            }
            if j == len {
                break 'repeat;
            }
            k = j.wrapping_add(1);
            while k < len {
                if self.external.c.memory.get(table.at(k).prefixLen()) > 0 && self.external.c.memory.get(table.at(k).prefixLen()) < self.external.c.memory.get(table.at(j).prefixLen()) {
                    j = k;
                }
                k = k.wrapping_add(1);
            }
            if j != i {
                self.external.c.memory.copy(tab, table.at(j));
                k = j;
                while k > i {
                    self.external.c.memory.copy(table.at(k), table.at(k.wrapping_sub(1)));
                    k = k.wrapping_sub(1);
                }
                self.external.c.memory.copy(table.at(i), tab);
            }
            i = i.wrapping_add(1);
        }
        self.external.c.memory.copy(table.at(i), table.at(len));
        if self.external.c.memory.get(table.rangeLen()) != 4294967295 {
            i = 0;
            prefix = 0;
            let old = prefix;
            prefix = old.wrapping_add(1);
            let old_2 = i;
            i = old_2.wrapping_add(1);
            self.external.c.memory.set(table.at(old_2).prefix(), old);
            while self.external.c.memory.get(table.at(i).rangeLen()) != 4294967295 {
                prefix <<= self.external.c.memory.get(table.at(i).prefixLen()).wrapping_sub(self.external.c.memory.get(table.at(i.wrapping_sub(1)).prefixLen()));
                let old_3 = prefix;
                prefix = old_3.wrapping_add(1);
                self.external.c.memory.set(table.at(i).prefix(), old_3);
                i = i.wrapping_add(1);
            }
        }
        self.external.c.memory.leave(frame);
    }

    fn JBIG2Bitmap_expand(&mut self, this: Ptr<JBIG2Bitmap>, newH: i32, pixel: u32) {
        if newH <= self.external.c.memory.get(this.h()) || self.external.c.memory.get(this.line()) <= 0 || newH >= 2147483646 / self.external.c.memory.get(this.line()) {
            return;
        }
        let value = self.grealloc(self.external.c.memory.get(this.data()).cast::<Void>(), newH * self.external.c.memory.get(this.line()) + 1).cast::<u8>();
        self.external.c.memory.set(this.data(), value);
        if pixel != 0 {
            self.external.c.memory.memset(self.external.c.memory.get(this.data()).at(self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())).cast::<Void>(), 255, ((newH - self.external.c.memory.get(this.h())) * self.external.c.memory.get(this.line())) as u64);
        } else {
            self.external.c.memory.memset(self.external.c.memory.get(this.data()).at(self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())).cast::<Void>(), 0, ((newH - self.external.c.memory.get(this.h())) * self.external.c.memory.get(this.line())) as u64);
        }
        self.external.c.memory.set(this.h(), newH);
        self.external.c.memory.set(self.external.c.memory.get(this.data()).at(self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())), 0);
    }

    fn JBIG2Bitmap_combine(&mut self, this: Ptr<JBIG2Bitmap>, bitmap: Ptr<JBIG2Bitmap>, x: i32, y: i32, combOp: u32) {
        let mut x0: i32 = 0;
        let mut x1: i32 = 0;
        let mut y0: i32 = 0;
        let mut y1: i32 = 0;
        let mut xx: i32 = 0;
        let mut yy: i32 = 0;
        let mut srcPtr: Ptr<u8> = Ptr::null();
        let mut destPtr: Ptr<u8> = Ptr::null();
        let mut dest: u8 = 0;
        let mut src0: u8 = 0;
        let mut src1: u8 = 0;
        let mut src: u8 = 0;
        let mut m1: u8 = 0;
        let mut m2: u8 = 0;
        let mut m3: u8 = 0;
        let mut s1: u32 = 0;
        let mut s2: u32 = 0;
        let mut oneByte: i32 = 0;
        if y < -2147483647 {
            return;
        }
        if y < 0 {
            y0 = -y;
        } else {
            y0 = 0;
        }
        if y > 2147483647 - self.external.c.memory.get(bitmap.h()) {
            return;
        }
        if y + self.external.c.memory.get(bitmap.h()) > self.external.c.memory.get(this.h()) {
            y1 = self.external.c.memory.get(this.h()) - y;
        } else {
            y1 = self.external.c.memory.get(bitmap.h());
        }
        if y0 >= y1 {
            return;
        }
        if x >= 0 {
            x0 = x & -8;
        } else {
            x0 = 0;
        }
        x1 = x + self.external.c.memory.get(bitmap.w());
        if x1 > self.external.c.memory.get(this.w()) {
            x1 = self.external.c.memory.get(this.w());
        }
        if x0 >= x1 {
            return;
        }
        s1 = (x & 7) as u32;
        s2 = 8_u32.wrapping_sub(s1);
        m1 = (255_i32 >> (x1 & 7)) as u8;
        m2 = (255_i32 << (if x1 & 7 == 0 { 0 } else { 8 - (x1 & 7) })) as u8;
        m3 = (255_i32 >> s1 & m2 as i32) as u8;
        oneByte = i32::from(x0 == x1 - 1 & -8);
        yy = y0;
        while yy < y1 {
            if oneByte != 0 {
                if x >= 0 {
                    destPtr = self.external.c.memory.get(this.data()).at((y + yy) * self.external.c.memory.get(this.line())).at(x >> 3);
                    srcPtr = self.external.c.memory.get(bitmap.data()).at(yy * self.external.c.memory.get(bitmap.line()));
                    dest = self.external.c.memory.get(destPtr);
                    src1 = self.external.c.memory.get(srcPtr);
                    match combOp {
                        0 => {
                            dest = (dest as i32 | (src1 as i32 >> s1 & m2 as i32) as u8 as i32) as u8;
                        }
                        1 => {
                            dest = (dest as i32 & ((65280 | src1 as i32) >> s1 | m1 as i32) as u8 as i32) as u8;
                        }
                        2 => {
                            dest = (dest as i32 ^ (src1 as i32 >> s1 & m2 as i32) as u8 as i32) as u8;
                        }
                        3 => {
                            dest = (dest as i32 ^ ((src1 as i32 ^ 255) >> s1 & m2 as i32) as u8 as i32) as u8;
                        }
                        4 => {
                            dest = (dest as i32 & !(m3 as i32) | src1 as i32 >> s1 & m3 as i32) as u8;
                        }
                        _ => {}
                    }
                    self.external.c.memory.set(destPtr, dest);
                } else {
                    destPtr = self.external.c.memory.get(this.data()).at((y + yy) * self.external.c.memory.get(this.line()));
                    srcPtr = self.external.c.memory.get(bitmap.data()).at(yy * self.external.c.memory.get(bitmap.line())).at(-x >> 3);
                    dest = self.external.c.memory.get(destPtr);
                    src1 = self.external.c.memory.get(srcPtr);
                    match combOp {
                        0 => {
                            dest = (dest as i32 | src1 as i32 & m2 as i32) as u8;
                        }
                        1 => {
                            dest = (dest as i32 & (src1 as i32 | m1 as i32)) as u8;
                        }
                        2 => {
                            dest = (dest as i32 ^ src1 as i32 & m2 as i32) as u8;
                        }
                        3 => {
                            dest = (dest as i32 ^ (src1 as i32 ^ 255) & m2 as i32) as u8;
                        }
                        4 => {
                            dest = (src1 as i32 & m2 as i32 | dest as i32 & m1 as i32) as u8;
                        }
                        _ => {}
                    }
                    self.external.c.memory.set(destPtr, dest);
                }
            } else {
                if x >= 0 {
                    destPtr = self.external.c.memory.get(this.data()).at((y + yy) * self.external.c.memory.get(this.line())).at(x >> 3);
                    srcPtr = self.external.c.memory.get(bitmap.data()).at(yy * self.external.c.memory.get(bitmap.line()));
                    let old = srcPtr;
                    srcPtr = old.at(1);
                    src1 = self.external.c.memory.get(old);
                    dest = self.external.c.memory.get(destPtr);
                    match combOp {
                        0 => {
                            dest = (dest as i32 | (src1 as i32 >> s1) as u8 as i32) as u8;
                        }
                        1 => {
                            dest = (dest as i32 & ((65280 | src1 as i32) >> s1) as u8 as i32) as u8;
                        }
                        2 => {
                            dest = (dest as i32 ^ (src1 as i32 >> s1) as u8 as i32) as u8;
                        }
                        3 => {
                            dest = (dest as i32 ^ ((src1 as i32 ^ 255) >> s1) as u8 as i32) as u8;
                        }
                        4 => {
                            dest = (dest as i32 & 255_i32 << s2 | src1 as i32 >> s1) as u8;
                        }
                        _ => {}
                    }
                    let old_2 = destPtr;
                    destPtr = old_2.at(1);
                    self.external.c.memory.set(old_2, dest);
                    xx = x0 + 8;
                } else {
                    destPtr = self.external.c.memory.get(this.data()).at((y + yy) * self.external.c.memory.get(this.line()));
                    srcPtr = self.external.c.memory.get(bitmap.data()).at(yy * self.external.c.memory.get(bitmap.line())).at(-x >> 3);
                    let old_3 = srcPtr;
                    srcPtr = old_3.at(1);
                    src1 = self.external.c.memory.get(old_3);
                    xx = x0;
                }
                while xx < x1 - 8 {
                    dest = self.external.c.memory.get(destPtr);
                    src0 = src1;
                    let old_4 = srcPtr;
                    srcPtr = old_4.at(1);
                    src1 = self.external.c.memory.get(old_4);
                    src = (((src0 as i32) << 8 | src1 as i32) >> s1) as u8;
                    match combOp {
                        0 => {
                            dest = (dest as i32 | src as i32) as u8;
                        }
                        1 => {
                            dest = (dest as i32 & src as i32) as u8;
                        }
                        2 => {
                            dest = (dest as i32 ^ src as i32) as u8;
                        }
                        3 => {
                            dest = (dest as i32 ^ (src as i32 ^ 255)) as u8;
                        }
                        4 => {
                            dest = src;
                        }
                        _ => {}
                    }
                    let old_5 = destPtr;
                    destPtr = old_5.at(1);
                    self.external.c.memory.set(old_5, dest);
                    xx += 8;
                }
                dest = self.external.c.memory.get(destPtr);
                src0 = src1;
                let old_6 = srcPtr;
                srcPtr = old_6.at(1);
                src1 = self.external.c.memory.get(old_6);
                src = (((src0 as i32) << 8 | src1 as i32) >> s1) as u8;
                match combOp {
                    0 => {
                        dest = (dest as i32 | src as i32 & m2 as i32) as u8;
                    }
                    1 => {
                        dest = (dest as i32 & (src as i32 | m1 as i32)) as u8;
                    }
                    2 => {
                        dest = (dest as i32 ^ src as i32 & m2 as i32) as u8;
                    }
                    3 => {
                        dest = (dest as i32 ^ (src as i32 ^ 255) & m2 as i32) as u8;
                    }
                    4 => {
                        dest = (src as i32 & m2 as i32 | dest as i32 & m1 as i32) as u8;
                    }
                    _ => {}
                }
                self.external.c.memory.set(destPtr, dest);
            }
            yy += 1;
        }
    }

    fn JBIG2Segment_setSegNum(&mut self, this: Ptr<JBIG2Segment>, segNumA: u32) {
        self.external.c.memory.set(this.segNum(), segNumA);
    }

    fn JBIG2PatternDict_drop(&mut self, this: Ptr<JBIG2PatternDict>) {
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 92);
        let mut i: u32 = 0;
        i = 0;
        while i < self.external.c.memory.get(this.size()) {
            self.JBIG2Bitmap_delete(self.external.c.memory.get(self.external.c.memory.get(this.bitmaps()).at(i)));
            i = i.wrapping_add(1);
        }
        self.gfree(self.external.c.memory.get(this.bitmaps()).cast::<Void>());
        self.JBIG2Segment_drop(this.cast::<JBIG2Segment>());
    }

    fn JBIG2PatternDict_getType(&mut self, this: Ptr<JBIG2PatternDict>) -> u32 {
        2
    }

    fn JBIG2PatternDict_new(&mut self, segNumA: u32, sizeA: u32) -> Ptr<JBIG2PatternDict> {
        let made: Ptr<JBIG2PatternDict> = self.external.c.memory.malloc(24).cast::<JBIG2PatternDict>();
        self.JBIG2PatternDict_init(made, segNumA, sizeA);
        made
    }

    fn JBIG2PatternDict_setBitmap(&mut self, this: Ptr<JBIG2PatternDict>, idx: u32, bitmap: Ptr<JBIG2Bitmap>) {
        self.external.c.memory.set(self.external.c.memory.get(this.bitmaps()).at(idx), bitmap);
    }

    fn JBIG2Stream_readLong(&mut self, this: Ptr<JBIG2Stream>, x: Ptr<i32>) -> i32 {
        let mut c0: i32 = 0;
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        let mut c3: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
        if c0 == -1 || {
            c1 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
            c1 == -1
        } || {
            c2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
            c2 == -1
        } || {
            c3 = self.Stream_getChar_virtual(self.external.c.memory.get(this.curStr()));
            c3 == -1
        } {
            return 0;
        }
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(4));
        self.external.c.memory.set(x, c0 << 24 | c1 << 16 | c2 << 8 | c3);
        if c0 & 128 != 0 {
            self.external.c.memory.set(x, self.external.c.memory.get(x) | 0);
        }
        1
    }

    fn JBIG2PatternDict_getSize(&mut self, this: Ptr<JBIG2PatternDict>) -> u32 {
        self.external.c.memory.get(this.size())
    }

    fn JBIG2PatternDict_getBitmap(&mut self, this: Ptr<JBIG2PatternDict>, idx: u32) -> Ptr<JBIG2Bitmap> {
        self.external.c.memory.get(self.external.c.memory.get(this.bitmaps()).at(idx))
    }

    fn JBIG2Bitmap_getWidth(&mut self, this: Ptr<JBIG2Bitmap>) -> i32 {
        self.external.c.memory.get(this.w())
    }

    fn JBIG2Bitmap_getHeight(&mut self, this: Ptr<JBIG2Bitmap>) -> i32 {
        self.external.c.memory.get(this.h())
    }

    fn JBIG2Bitmap_clearToOne(&mut self, this: Ptr<JBIG2Bitmap>) {
        self.external.c.memory.memset(self.external.c.memory.get(this.data()).cast::<Void>(), 255, (self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())) as u64);
    }

    fn JBIG2Bitmap_clearToZero(&mut self, this: Ptr<JBIG2Bitmap>) {
        self.external.c.memory.memset(self.external.c.memory.get(this.data()).cast::<Void>(), 0, (self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())) as u64);
    }

    fn JBIG2Bitmap_setPixel(&mut self, this: Ptr<JBIG2Bitmap>, x: i32, y: i32) {
        let place = self.external.c.memory.get(this.data()).at(y * self.external.c.memory.get(this.line()) + (x >> 3));
        self.external.c.memory.set(place, (self.external.c.memory.get(place) as i32 | (1_i32 << 7 - (x & 7)) as u8 as i32) as u8);
    }

    fn JBIG2Bitmap_getPixel(&mut self, this: Ptr<JBIG2Bitmap>, x: i32, y: i32) -> i32 {
        if x < 0 || x >= self.external.c.memory.get(this.w()) || y < 0 || y >= self.external.c.memory.get(this.h()) { 0 } else { self.external.c.memory.get(self.external.c.memory.get(this.data()).at(y * self.external.c.memory.get(this.line()) + (x >> 3))) as i32 >> 7 - (x & 7) & 1 }
    }

    fn JBIG2Stream_discardSegment(&mut self, this: Ptr<JBIG2Stream>, segNum: u32) {
        let mut seg: Ptr<JBIG2Segment> = Ptr::null();
        let mut i: i32 = 0;
        i = 0;
        while i < self.GList_getLength(self.external.c.memory.get(this.globalSegments())) {
            seg = self.GList_get(self.external.c.memory.get(this.globalSegments()), i).cast::<JBIG2Segment>();
            if self.JBIG2Segment_getSegNum(seg) == segNum {
                self.GList_del(self.external.c.memory.get(this.globalSegments()), i);
                return;
            }
            i += 1;
        }
        i = 0;
        while i < self.GList_getLength(self.external.c.memory.get(this.segments())) {
            seg = self.GList_get(self.external.c.memory.get(this.segments()), i).cast::<JBIG2Segment>();
            if self.JBIG2Segment_getSegNum(seg) == segNum {
                self.GList_del(self.external.c.memory.get(this.segments()), i);
                return;
            }
            i += 1;
        }
    }

    fn JBIG2CodeTable_drop(&mut self, this: Ptr<JBIG2CodeTable>) {
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 93);
        self.gfree(self.external.c.memory.get(this.table()).cast::<Void>());
        self.JBIG2Segment_drop(this.cast::<JBIG2Segment>());
    }

    fn JBIG2CodeTable_getType(&mut self, this: Ptr<JBIG2CodeTable>) -> u32 {
        3
    }

    fn JBIG2CodeTable_new(&mut self, segNumA: u32, tableA: Ptr<JBIG2HuffmanTable>) -> Ptr<JBIG2CodeTable> {
        let made: Ptr<JBIG2CodeTable> = self.external.c.memory.malloc(16).cast::<JBIG2CodeTable>();
        self.JBIG2CodeTable_init(made, segNumA, tableA);
        made
    }

    fn JBIG2MMRDecoder_reset(&mut self, this: Ptr<JBIG2MMRDecoder>) {
        self.external.c.memory.set(this.buf(), 0);
        self.external.c.memory.set(this.bufLen(), 0);
        self.external.c.memory.set(this.nBytesRead(), 0);
    }

    fn JBIG2Segment_getSegNum(&mut self, this: Ptr<JBIG2Segment>) -> u32 {
        self.external.c.memory.get(this.segNum())
    }

    fn JBIG2HuffmanDecoder_readBit(&mut self, this: Ptr<JBIG2HuffmanDecoder>) -> u32 {
        if self.external.c.memory.get(this.bufLen()) == 0 {
            let value = self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) as u32;
            self.external.c.memory.set(this.buf(), value);
            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
            self.external.c.memory.set(this.bufLen(), 8);
        }
        self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_sub(1));
        self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()) & 1
    }

    fn JBIG2Bitmap_getPixelPtr(&mut self, this: Ptr<JBIG2Bitmap>, x: i32, y: i32, ptr: Ptr<JBIG2BitmapPtr>) {
        if y < 0 || y >= self.external.c.memory.get(this.h()) || x >= self.external.c.memory.get(this.w()) {
            self.external.c.memory.set(ptr.p(), Ptr::null());
            self.external.c.memory.set(ptr.shift(), 0);
            self.external.c.memory.set(ptr.x(), 0);
        } else if x < 0 {
            self.external.c.memory.set(ptr.p(), self.external.c.memory.get(this.data()).at(y * self.external.c.memory.get(this.line())));
            self.external.c.memory.set(ptr.shift(), 7);
            self.external.c.memory.set(ptr.x(), x);
        } else {
            self.external.c.memory.set(ptr.p(), self.external.c.memory.get(this.data()).at(y * self.external.c.memory.get(this.line()) + (x >> 3)));
            self.external.c.memory.set(ptr.shift(), 7 - (x & 7));
            self.external.c.memory.set(ptr.x(), x);
        }
    }

    fn JBIG2Bitmap_nextPixel(&mut self, this: Ptr<JBIG2Bitmap>, ptr: Ptr<JBIG2BitmapPtr>) -> i32 {
        let mut pix: i32 = 0;
        if self.external.c.memory.get(ptr.p()).is_null() {
            pix = 0;
        } else if self.external.c.memory.get(ptr.x()) < 0 {
            self.external.c.memory.set(ptr.x(), self.external.c.memory.get(ptr.x()) + 1);
            pix = 0;
        } else {
            pix = self.external.c.memory.get(self.external.c.memory.get(ptr.p())) as i32 >> self.external.c.memory.get(ptr.shift()) & 1;
            self.external.c.memory.set(ptr.x(), self.external.c.memory.get(ptr.x()) + 1);
            if self.external.c.memory.get(ptr.x()) == self.external.c.memory.get(this.w()) {
                self.external.c.memory.set(ptr.p(), Ptr::null());
            } else if self.external.c.memory.get(ptr.shift()) == 0 {
                self.external.c.memory.set(ptr.p(), self.external.c.memory.get(ptr.p()).at(1));
                self.external.c.memory.set(ptr.shift(), 7);
            } else {
                self.external.c.memory.set(ptr.shift(), self.external.c.memory.get(ptr.shift()) - 1);
            }
        }
        pix
    }

    fn JBIG2Bitmap_clearPixel(&mut self, this: Ptr<JBIG2Bitmap>, x: i32, y: i32) {
        let place = self.external.c.memory.get(this.data()).at(y * self.external.c.memory.get(this.line()) + (x >> 3));
        self.external.c.memory.set(place, (self.external.c.memory.get(place) as i32 & (32639_i32 >> (x & 7)) as u8 as i32) as u8);
    }

    fn JBIG2MMRDecoder_get2DCode(&mut self, this: Ptr<JBIG2MMRDecoder>) -> i32 {
        let mut p: Ptr<CCITTCode> = Ptr::null();
        if self.external.c.memory.get(this.bufLen()) == 0 {
            let value = (self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) & 255) as u32;
            self.external.c.memory.set(this.buf(), value);
            self.external.c.memory.set(this.bufLen(), 8);
            self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(1));
            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
            p = self.external.c.twoDimTab1.at(self.external.c.memory.get(this.buf()) >> 1 & 127);
        } else if self.external.c.memory.get(this.bufLen()) >= 7 {
            p = self.external.c.twoDimTab1.at(self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(7) & 127);
        } else {
            p = self.external.c.twoDimTab1.at(self.external.c.memory.get(this.buf()) << 7_u32.wrapping_sub(self.external.c.memory.get(this.bufLen())) & 127);
            if (self.external.c.memory.get(p.bits()) as i32) < 0 || self.external.c.memory.get(p.bits()) as i32 > self.external.c.memory.get(this.bufLen()) as i32 {
                let value_2 = self.external.c.memory.get(this.buf()) << 8 | (self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) & 255) as u32;
                self.external.c.memory.set(this.buf(), value_2);
                self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_add(8));
                self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(1));
                self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
                p = self.external.c.twoDimTab1.at(self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(7) & 127);
            }
        }
        if (self.external.c.memory.get(p.bits()) as i32) < 0 {
            let value_3 = self.Stream_getPos_virtual(self.external.c.memory.get(this.str()));
            self.c_error(1, value_3, c!(b"Bad two dim code in JBIG2 MMR stream"), &[]);
            return -1;
        }
        self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_sub(self.external.c.memory.get(p.bits()) as u32));
        self.external.c.memory.get(p.n()) as i32
    }

    fn JBIG2Stream_mmrAddPixels(&mut self, this: Ptr<JBIG2Stream>, mut a1: i32, blackPixels: i32, codingLine: Ptr<i32>, a0i: Ptr<i32>, w: i32) {
        if a1 > self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) {
            if a1 > w {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"JBIG2 MMR row is wrong length ({0:d})"), &[a1.into()]);
                a1 = w;
            }
            if self.external.c.memory.get(a0i) & 1 ^ blackPixels != 0 {
                self.external.c.memory.set(a0i, self.external.c.memory.get(a0i) + 1);
            }
            self.external.c.memory.set(codingLine.at(self.external.c.memory.get(a0i)), a1);
        }
    }

    fn JBIG2MMRDecoder_getBlackCode(&mut self, this: Ptr<JBIG2MMRDecoder>) -> i32 {
        let mut p: Ptr<CCITTCode> = Ptr::null();
        let mut code: u32 = 0;
        if self.external.c.memory.get(this.bufLen()) == 0 {
            let value = (self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) & 255) as u32;
            self.external.c.memory.set(this.buf(), value);
            self.external.c.memory.set(this.bufLen(), 8);
            self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(1));
            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
        }
        while true {
            if self.external.c.memory.get(this.bufLen()) >= 10 && self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(6) & 63 == 0 {
                if self.external.c.memory.get(this.bufLen()) <= 13 {
                    code = self.external.c.memory.get(this.buf()) << 13_u32.wrapping_sub(self.external.c.memory.get(this.bufLen()));
                } else {
                    code = self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(13);
                }
                p = self.external.c.blackTab1.at(code & 127);
            } else if self.external.c.memory.get(this.bufLen()) >= 7 && self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(4) & 15 == 0 && self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(6) & 3 != 0 {
                if self.external.c.memory.get(this.bufLen()) <= 12 {
                    code = self.external.c.memory.get(this.buf()) << 12_u32.wrapping_sub(self.external.c.memory.get(this.bufLen()));
                } else {
                    code = self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(12);
                }
                p = self.external.c.blackTab2.at((code & 255).wrapping_sub(64));
            } else {
                if self.external.c.memory.get(this.bufLen()) <= 6 {
                    code = self.external.c.memory.get(this.buf()) << 6_u32.wrapping_sub(self.external.c.memory.get(this.bufLen()));
                } else {
                    code = self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(6);
                }
                p = self.external.c.blackTab3.at(code & 63);
            }
            if self.external.c.memory.get(p.bits()) as i32 > 0 && (self.external.c.memory.get(p.bits()) as i32) <= self.external.c.memory.get(this.bufLen()) as i32 {
                self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_sub(self.external.c.memory.get(p.bits()) as u32));
                return self.external.c.memory.get(p.n()) as i32;
            }
            if self.external.c.memory.get(this.bufLen()) >= 13 {
                break;
            }
            let value_2 = self.external.c.memory.get(this.buf()) << 8 | (self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) & 255) as u32;
            self.external.c.memory.set(this.buf(), value_2);
            self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_add(8));
            self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(1));
            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
        }
        let value_3 = self.Stream_getPos_virtual(self.external.c.memory.get(this.str()));
        self.c_error(1, value_3, c!(b"Bad black code in JBIG2 MMR stream"), &[]);
        self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_sub(1));
        1
    }

    fn JBIG2MMRDecoder_getWhiteCode(&mut self, this: Ptr<JBIG2MMRDecoder>) -> i32 {
        let mut p: Ptr<CCITTCode> = Ptr::null();
        let mut code: u32 = 0;
        if self.external.c.memory.get(this.bufLen()) == 0 {
            let value = (self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) & 255) as u32;
            self.external.c.memory.set(this.buf(), value);
            self.external.c.memory.set(this.bufLen(), 8);
            self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(1));
            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
        }
        while true {
            if self.external.c.memory.get(this.bufLen()) >= 11 && self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(7) & 127 == 0 {
                if self.external.c.memory.get(this.bufLen()) <= 12 {
                    code = self.external.c.memory.get(this.buf()) << 12_u32.wrapping_sub(self.external.c.memory.get(this.bufLen()));
                } else {
                    code = self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(12);
                }
                p = self.external.c.whiteTab1.at(code & 31);
            } else {
                if self.external.c.memory.get(this.bufLen()) <= 9 {
                    code = self.external.c.memory.get(this.buf()) << 9_u32.wrapping_sub(self.external.c.memory.get(this.bufLen()));
                } else {
                    code = self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(9);
                }
                p = self.external.c.whiteTab2.at(code & 511);
            }
            if self.external.c.memory.get(p.bits()) as i32 > 0 && (self.external.c.memory.get(p.bits()) as i32) <= self.external.c.memory.get(this.bufLen()) as i32 {
                self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_sub(self.external.c.memory.get(p.bits()) as u32));
                return self.external.c.memory.get(p.n()) as i32;
            }
            if self.external.c.memory.get(this.bufLen()) >= 12 {
                break;
            }
            let value_2 = self.external.c.memory.get(this.buf()) << 8 | (self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) & 255) as u32;
            self.external.c.memory.set(this.buf(), value_2);
            self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_add(8));
            self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(1));
            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
        }
        let value_3 = self.Stream_getPos_virtual(self.external.c.memory.get(this.str()));
        self.c_error(1, value_3, c!(b"Bad white code in JBIG2 MMR stream"), &[]);
        self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_sub(1));
        1
    }

    fn JBIG2Stream_mmrAddPixelsNeg(&mut self, this: Ptr<JBIG2Stream>, mut a1: i32, blackPixels: i32, codingLine: Ptr<i32>, a0i: Ptr<i32>, w: i32) {
        if a1 > self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) {
            if a1 > w {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"JBIG2 MMR row is wrong length ({0:d})"), &[a1.into()]);
                a1 = w;
            }
            if self.external.c.memory.get(a0i) & 1 ^ blackPixels != 0 {
                self.external.c.memory.set(a0i, self.external.c.memory.get(a0i) + 1);
            }
            self.external.c.memory.set(codingLine.at(self.external.c.memory.get(a0i)), a1);
        } else if a1 < self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i))) {
            if a1 < 0 {
                let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_2, c!(b"Invalid JBIG2 MMR code"), &[]);
                a1 = 0;
            }
            while self.external.c.memory.get(a0i) > 0 && a1 <= self.external.c.memory.get(codingLine.at(self.external.c.memory.get(a0i) - 1)) {
                self.external.c.memory.set(a0i, self.external.c.memory.get(a0i) - 1);
            }
            self.external.c.memory.set(codingLine.at(self.external.c.memory.get(a0i)), a1);
        }
    }

    fn JBIG2MMRDecoder_skipTo(&mut self, this: Ptr<JBIG2MMRDecoder>, length: u32) {
        let mut n: i32 = 0;
        n = self.Stream_discardChars_virtual(self.external.c.memory.get(this.str()), length.wrapping_sub(self.external.c.memory.get(this.nBytesRead()))) as i32;
        self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(n as u32));
        self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(n as u32));
    }

    fn JBIG2MMRDecoder_get24Bits(&mut self, this: Ptr<JBIG2MMRDecoder>) -> u32 {
        while self.external.c.memory.get(this.bufLen()) < 24 {
            let value = self.external.c.memory.get(this.buf()) << 8 | (self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) & 255) as u32;
            self.external.c.memory.set(this.buf(), value);
            self.external.c.memory.set(this.bufLen(), self.external.c.memory.get(this.bufLen()).wrapping_add(8));
            self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(1));
            self.external.c.memory.set(this.byteCounter(), self.external.c.memory.get(this.byteCounter()).wrapping_add(1));
        }
        self.external.c.memory.get(this.buf()) >> self.external.c.memory.get(this.bufLen()).wrapping_sub(24) & 16777215
    }

    fn JBIG2Bitmap_duplicateRow(&mut self, this: Ptr<JBIG2Bitmap>, yDest: i32, ySrc: i32) {
        self.external.c.memory.memcpy(self.external.c.memory.get(this.data()).at(yDest * self.external.c.memory.get(this.line())).cast::<Void>(), self.external.c.memory.get(this.data()).at(ySrc * self.external.c.memory.get(this.line())).cast::<Void>(), self.external.c.memory.get(this.line()) as u64);
    }

    fn JBIG2Bitmap_getLineSize(&mut self, this: Ptr<JBIG2Bitmap>) -> i32 {
        self.external.c.memory.get(this.line())
    }

    fn JBIG2Segment_drop(&mut self, this: Ptr<JBIG2Segment>) {
        self.external.c.memory.set(this.class(), 88);
    }

    fn JBIG2Bitmap_init(&mut self, this: Ptr<JBIG2Bitmap>, segNumA: u32, wA: i32, hA: i32) {
        self.JBIG2Segment_init(this.cast::<JBIG2Segment>(), segNumA);
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 89);
        self.external.c.memory.set(this.w(), wA);
        self.external.c.memory.set(this.h(), hA);
        self.external.c.memory.set(this.line(), wA + 7 >> 3);
        if self.external.c.memory.get(this.w()) <= 0 || self.external.c.memory.get(this.h()) <= 0 || self.external.c.memory.get(this.line()) <= 0 || self.external.c.memory.get(this.h()) >= 2147483646 / self.external.c.memory.get(this.line()) {
            self.external.c.memory.set(this.h(), -1);
            self.external.c.memory.set(this.line(), 2);
        }
        let value = self.gmalloc(self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line()) + 1).cast::<u8>();
        self.external.c.memory.set(this.data(), value);
        self.external.c.memory.set(self.external.c.memory.get(this.data()).at(self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())), 0);
    }

    fn JBIG2SymbolDict_init(&mut self, this: Ptr<JBIG2SymbolDict>, segNumA: u32, sizeA: u32) {
        self.JBIG2Segment_init(this.cast::<JBIG2Segment>(), segNumA);
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 91);
        let mut i: u32 = 0;
        self.external.c.memory.set(this.size(), sizeA);
        let value = self.gmallocn(self.external.c.memory.get(this.size()) as i32, 8).cast::<Ptr<JBIG2Bitmap>>();
        self.external.c.memory.set(this.bitmaps(), value);
        i = 0;
        while i < self.external.c.memory.get(this.size()) {
            self.external.c.memory.set(self.external.c.memory.get(this.bitmaps()).at(i), Ptr::null());
            i = i.wrapping_add(1);
        }
        self.external.c.memory.set(this.genericRegionStats(), Ptr::null());
        self.external.c.memory.set(this.refinementRegionStats(), Ptr::null());
    }

    fn JBIG2Bitmap_new_2(&mut self, segNumA: u32, bitmap: Ptr<JBIG2Bitmap>) -> Ptr<JBIG2Bitmap> {
        let made: Ptr<JBIG2Bitmap> = self.external.c.memory.malloc(32).cast::<JBIG2Bitmap>();
        self.JBIG2Bitmap_init_2(made, segNumA, bitmap);
        made
    }

    fn JBIG2PatternDict_init(&mut self, this: Ptr<JBIG2PatternDict>, segNumA: u32, sizeA: u32) {
        self.JBIG2Segment_init(this.cast::<JBIG2Segment>(), segNumA);
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 92);
        self.external.c.memory.set(this.size(), sizeA);
        let value = self.gmallocn(self.external.c.memory.get(this.size()) as i32, 8).cast::<Ptr<JBIG2Bitmap>>();
        self.external.c.memory.set(this.bitmaps(), value);
    }

    fn JBIG2CodeTable_init(&mut self, this: Ptr<JBIG2CodeTable>, segNumA: u32, tableA: Ptr<JBIG2HuffmanTable>) {
        self.JBIG2Segment_init(this.cast::<JBIG2Segment>(), segNumA);
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 93);
        self.external.c.memory.set(this.table(), tableA);
    }

    fn JBIG2Segment_init(&mut self, this: Ptr<JBIG2Segment>, segNumA: u32) {
        self.external.c.memory.set(this.class(), 88);
        self.external.c.memory.set(this.segNum(), segNumA);
    }

    fn JBIG2Bitmap_init_2(&mut self, this: Ptr<JBIG2Bitmap>, segNumA: u32, bitmap: Ptr<JBIG2Bitmap>) {
        self.JBIG2Segment_init(this.cast::<JBIG2Segment>(), segNumA);
        self.external.c.memory.set(this.cast::<JBIG2Segment>().class(), 89);
        self.external.c.memory.set(this.w(), self.external.c.memory.get(bitmap.w()));
        self.external.c.memory.set(this.h(), self.external.c.memory.get(bitmap.h()));
        self.external.c.memory.set(this.line(), self.external.c.memory.get(bitmap.line()));
        if self.external.c.memory.get(this.w()) <= 0 || self.external.c.memory.get(this.h()) <= 0 || self.external.c.memory.get(this.line()) <= 0 || self.external.c.memory.get(this.h()) >= 2147483646 / self.external.c.memory.get(this.line()) {
            self.external.c.memory.set(this.h(), -1);
            self.external.c.memory.set(this.line(), 2);
        }
        let value = self.gmalloc(self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line()) + 1).cast::<u8>();
        self.external.c.memory.set(this.data(), value);
        self.external.c.memory.memcpy(self.external.c.memory.get(this.data()).cast::<Void>(), self.external.c.memory.get(bitmap.data()).cast::<Void>(), (self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())) as u64);
        self.external.c.memory.set(self.external.c.memory.get(this.data()).at(self.external.c.memory.get(this.h()) * self.external.c.memory.get(this.line())), 0);
    }

    fn JBIG2Segment_drop_virtual(&mut self, this: Ptr<JBIG2Segment>) {
        match self.external.c.memory.get(this.class()) {
            89 => {
                self.JBIG2Bitmap_drop(this.cast::<JBIG2Bitmap>());
            }
            91 => {
                self.JBIG2SymbolDict_drop(this.cast::<JBIG2SymbolDict>());
            }
            92 => {
                self.JBIG2PatternDict_drop(this.cast::<JBIG2PatternDict>());
            }
            93 => {
                self.JBIG2CodeTable_drop(this.cast::<JBIG2CodeTable>());
            }
            88 => {
                self.JBIG2Segment_drop(this);
            }
            _ => {}
        }
    }

    fn JBIG2Segment_getType_virtual(&mut self, this: Ptr<JBIG2Segment>) -> u32 {
        match self.external.c.memory.get(this.class()) {
            89 => {
                return self.JBIG2Bitmap_getType(this.cast::<JBIG2Bitmap>());
            }
            91 => {
                return self.JBIG2SymbolDict_getType(this.cast::<JBIG2SymbolDict>());
            }
            92 => {
                return self.JBIG2PatternDict_getType(this.cast::<JBIG2PatternDict>());
            }
            93 => {
                return self.JBIG2CodeTable_getType(this.cast::<JBIG2CodeTable>());
            }
            _ => {}
        }
        unreachable!("C gives this no value")
    }
}
