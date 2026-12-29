//! From `JPXStream`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn JPXStream_reset(&mut self, this: Ptr<JPXStream>) {
        self.external.c.memory.set(this.img().ySize(), 0);
        self.Stream_reset_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
        self.external.c.memory.set(this.decoded(), 0);
    }

    pub(crate) fn JPXStream_getChar(&mut self, this: Ptr<JPXStream>) -> i32 {
        let mut c: i32 = 0;
        if self.external.c.memory.get(this.decoded()) == 0 {
            self.JPXStream_decodeImage(this);
        }
        if self.external.c.memory.get(this.readBufLen()) < 8 {
            self.JPXStream_fillReadBuf(this);
        }
        if self.external.c.memory.get(this.readBufLen()) == 8 {
            c = (self.external.c.memory.get(this.readBuf()) & 255) as i32;
            self.external.c.memory.set(this.readBufLen(), 0);
        } else if self.external.c.memory.get(this.readBufLen()) > 8 {
            c = (self.external.c.memory.get(this.readBuf()) >> self.external.c.memory.get(this.readBufLen()).wrapping_sub(8) & 255) as i32;
            self.external.c.memory.set(this.readBufLen(), self.external.c.memory.get(this.readBufLen()).wrapping_sub(8));
        } else if self.external.c.memory.get(this.readBufLen()) == 0 {
            c = -1;
        } else {
            c = (self.external.c.memory.get(this.readBuf()) << 8_u32.wrapping_sub(self.external.c.memory.get(this.readBufLen())) & 255) as i32;
            self.external.c.memory.set(this.readBufLen(), 0);
        }
        c
    }

    pub(crate) fn JPXStream_copy(&mut self, this: Ptr<JPXStream>) -> Ptr<Stream> {
        let value = self.Stream_copy_virtual(self.external.c.memory.get(this.cast::<FilterStream>().str()));
        self.JPXStream_new(value).cast::<Stream>()
    }

    pub(crate) fn JPXStream_drop(&mut self, this: Ptr<JPXStream>) {
        self.external.c.memory.set(this.cast::<Stream>().class(), 94);
        self.Stream_close_virtual(this.cast::<Stream>());
        self.BufStream_delete(self.external.c.memory.get(this.bufStr()));
        self.FilterStream_drop(this.cast::<FilterStream>());
    }

    pub(crate) fn JPXStream_lookChar(&mut self, this: Ptr<JPXStream>) -> i32 {
        let mut c: i32 = 0;
        if self.external.c.memory.get(this.decoded()) == 0 {
            self.JPXStream_decodeImage(this);
        }
        if self.external.c.memory.get(this.readBufLen()) < 8 {
            self.JPXStream_fillReadBuf(this);
        }
        if self.external.c.memory.get(this.readBufLen()) == 8 {
            c = (self.external.c.memory.get(this.readBuf()) & 255) as i32;
        } else if self.external.c.memory.get(this.readBufLen()) > 8 {
            c = (self.external.c.memory.get(this.readBuf()) >> self.external.c.memory.get(this.readBufLen()).wrapping_sub(8) & 255) as i32;
        } else if self.external.c.memory.get(this.readBufLen()) == 0 {
            c = -1;
        } else {
            c = (self.external.c.memory.get(this.readBuf()) << 8_u32.wrapping_sub(self.external.c.memory.get(this.readBufLen())) & 255) as i32;
        }
        c
    }

    pub(crate) fn JPXStream_close(&mut self, this: Ptr<JPXStream>) {
        let mut tile: Ptr<JPXTile> = Ptr::null();
        let mut tileComp: Ptr<JPXTileComp> = Ptr::null();
        let mut resLevel: Ptr<JPXResLevel> = Ptr::null();
        let mut precinct: Ptr<JPXPrecinct> = Ptr::null();
        let mut subband: Ptr<JPXSubband> = Ptr::null();
        let mut cb: Ptr<JPXCodeBlock> = Ptr::null();
        let mut comp: u32 = 0;
        let mut i: u32 = 0;
        let mut k: u32 = 0;
        let mut r: u32 = 0;
        let mut pre: u32 = 0;
        let mut sb: u32 = 0;
        self.gfree(self.external.c.memory.get(this.bpc()).cast::<Void>());
        self.external.c.memory.set(this.bpc(), Ptr::null());
        if self.external.c.memory.get(this.havePalette()) != 0 {
            self.gfree(self.external.c.memory.get(this.palette().bpc()).cast::<Void>());
            self.gfree(self.external.c.memory.get(this.palette().c()).cast::<Void>());
            self.external.c.memory.set(this.havePalette(), 0);
        }
        if self.external.c.memory.get(this.haveCompMap()) != 0 {
            self.gfree(self.external.c.memory.get(this.compMap().comp()).cast::<Void>());
            self.gfree(self.external.c.memory.get(this.compMap().type_()).cast::<Void>());
            self.gfree(self.external.c.memory.get(this.compMap().pComp()).cast::<Void>());
            self.external.c.memory.set(this.haveCompMap(), 0);
        }
        if self.external.c.memory.get(this.haveChannelDefn()) != 0 {
            self.gfree(self.external.c.memory.get(this.channelDefn().idx()).cast::<Void>());
            self.gfree(self.external.c.memory.get(this.channelDefn().type_()).cast::<Void>());
            self.gfree(self.external.c.memory.get(this.channelDefn().assoc()).cast::<Void>());
            self.external.c.memory.set(this.haveChannelDefn(), 0);
        }
        if !self.external.c.memory.get(this.img().tiles()).is_null() {
            i = 0;
            while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                tile = self.external.c.memory.get(this.img().tiles()).at(i);
                if !self.external.c.memory.get(tile.tileComps()).is_null() {
                    comp = 0;
                    while comp < self.external.c.memory.get(this.img().nComps()) {
                        tileComp = self.external.c.memory.get(tile.tileComps()).at(comp);
                        self.gfree(self.external.c.memory.get(tileComp.quantSteps()).cast::<Void>());
                        self.gfree(self.external.c.memory.get(tileComp.data()).cast::<Void>());
                        self.gfree(self.external.c.memory.get(tileComp.buf()).cast::<Void>());
                        if !self.external.c.memory.get(tileComp.resLevels()).is_null() {
                            r = 0;
                            while r <= self.external.c.memory.get(tileComp.nDecompLevels()) {
                                resLevel = self.external.c.memory.get(tileComp.resLevels()).at(r);
                                if !self.external.c.memory.get(resLevel.precincts()).is_null() {
                                    pre = 0;
                                    while pre < self.external.c.memory.get(resLevel.nPrecincts()) {
                                        precinct = self.external.c.memory.get(resLevel.precincts()).at(pre);
                                        if !self.external.c.memory.get(precinct.subbands()).is_null() {
                                            sb = 0;
                                            while sb < (if r == 0 { 1 } else { 3 }) as u32 {
                                                subband = self.external.c.memory.get(precinct.subbands()).at(sb);
                                                self.gfree(self.external.c.memory.get(subband.inclusion()).cast::<Void>());
                                                self.gfree(self.external.c.memory.get(subband.zeroBitPlane()).cast::<Void>());
                                                if !self.external.c.memory.get(subband.cbs()).is_null() {
                                                    k = 0;
                                                    while k < self.external.c.memory.get(subband.nXCBs()).wrapping_mul(self.external.c.memory.get(subband.nYCBs())) {
                                                        cb = self.external.c.memory.get(subband.cbs()).at(k);
                                                        self.gfree(self.external.c.memory.get(cb.dataLen()).cast::<Void>());
                                                        self.gfree(self.external.c.memory.get(cb.touched()).cast::<Void>());
                                                        if !self.external.c.memory.get(cb.arithDecoder()).is_null() {
                                                            self.JArithmeticDecoder_delete(self.external.c.memory.get(cb.arithDecoder()));
                                                        }
                                                        if !self.external.c.memory.get(cb.stats()).is_null() {
                                                            self.JArithmeticDecoderStats_delete(self.external.c.memory.get(cb.stats()));
                                                        }
                                                        k = k.wrapping_add(1);
                                                    }
                                                    self.gfree(self.external.c.memory.get(subband.cbs()).cast::<Void>());
                                                }
                                                sb = sb.wrapping_add(1);
                                            }
                                            self.gfree(self.external.c.memory.get(precinct.subbands()).cast::<Void>());
                                        }
                                        pre = pre.wrapping_add(1);
                                    }
                                    self.gfree(self.external.c.memory.get(resLevel.precincts()).cast::<Void>());
                                }
                                r = r.wrapping_add(1);
                            }
                            self.gfree(self.external.c.memory.get(tileComp.resLevels()).cast::<Void>());
                        }
                        comp = comp.wrapping_add(1);
                    }
                    self.gfree(self.external.c.memory.get(tile.tileComps()).cast::<Void>());
                }
                i = i.wrapping_add(1);
            }
            self.gfree(self.external.c.memory.get(this.img().tiles()).cast::<Void>());
            self.external.c.memory.set(this.img().tiles(), Ptr::null());
        }
        self.Stream_close_virtual(self.external.c.memory.get(this.bufStr()).cast::<FilterStream>().cast::<Stream>());
    }

    pub(crate) fn JPXStream_new(&mut self, strA: Ptr<Stream>) -> Ptr<JPXStream> {
        let made: Ptr<JPXStream> = self.external.c.memory.malloc(328).cast::<JPXStream>();
        self.JPXStream_init(made, strA);
        made
    }

    fn JPXStream_decodeImage(&mut self, this: Ptr<JPXStream>) {
        if self.JPXStream_readBoxes(this) as i32 == 2 {
            self.external.c.memory.set(this.curY(), self.external.c.memory.get(this.img().ySize()) >> self.external.c.memory.get(this.reduction()));
        } else {
            self.external.c.memory.set(this.curY(), self.external.c.memory.get(this.img().yOffsetR()));
        }
        self.external.c.memory.set(this.curX(), self.external.c.memory.get(this.img().xOffsetR()));
        self.external.c.memory.set(this.curComp(), 0);
        self.external.c.memory.set(this.readBufLen(), 0);
        self.external.c.memory.set(this.decoded(), 1);
    }

    fn JPXStream_fillReadBuf(&mut self, this: Ptr<JPXStream>) {
        let mut tileComp: Ptr<JPXTileComp> = Ptr::null();
        let mut tileIdx: u32 = 0;
        let mut tx: u32 = 0;
        let mut ty: u32 = 0;
        let mut pix: i32 = 0;
        let mut pixBits: i32 = 0;
        let mut k: i32 = 0;
        let mut eol: i32 = 0;
        loop {
            if self.external.c.memory.get(this.curY()) >= self.external.c.memory.get(this.img().ySize()) >> self.external.c.memory.get(this.reduction()) {
                return;
            }
            tileIdx = ((self.external.c.memory.get(this.curY()) << self.external.c.memory.get(this.reduction())).wrapping_sub(self.external.c.memory.get(this.img().yTileOffset())) / self.external.c.memory.get(this.img().yTileSize())).wrapping_mul(self.external.c.memory.get(this.img().nXTiles())).wrapping_add((self.external.c.memory.get(this.curX()) << self.external.c.memory.get(this.reduction())).wrapping_sub(self.external.c.memory.get(this.img().xTileOffset())) / self.external.c.memory.get(this.img().xTileSize()));
            tileComp = self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(tileIdx).tileComps()).at(self.external.c.memory.get(this.curComp()));
            tx = self.external.c.memory.get(this.curX()) / self.external.c.memory.get(tileComp.hSep());
            if tx < self.external.c.memory.get(tileComp.x0r()) {
                tx = 0;
            } else {
                tx = tx.wrapping_sub(self.external.c.memory.get(tileComp.x0r()));
            }
            ty = self.external.c.memory.get(this.curY()) / self.external.c.memory.get(tileComp.vSep());
            if ty < self.external.c.memory.get(tileComp.y0r()) {
                ty = 0;
            } else {
                ty = ty.wrapping_sub(self.external.c.memory.get(tileComp.y0r()));
            }
            pix = self.external.c.memory.get(self.external.c.memory.get(tileComp.data()).at(ty.wrapping_mul(self.external.c.memory.get(tileComp.w())).wrapping_add(tx)));
            pixBits = self.external.c.memory.get(tileComp.prec()) as i32;
            eol = 0;
            self.external.c.memory.set(this.curComp(), self.external.c.memory.get(this.curComp()).wrapping_add(1));
            if self.external.c.memory.get(this.curComp()) == self.external.c.memory.get(this.img().nComps()) {
                self.external.c.memory.set(this.curComp(), 0);
                self.external.c.memory.set(this.curX(), self.external.c.memory.get(this.curX()).wrapping_add(1));
                if self.external.c.memory.get(this.curX()) == self.external.c.memory.get(this.img().xSize()) >> self.external.c.memory.get(this.reduction()) {
                    self.external.c.memory.set(this.curX(), self.external.c.memory.get(this.img().xOffsetR()));
                    self.external.c.memory.set(this.curY(), self.external.c.memory.get(this.curY()).wrapping_add(1));
                    eol = 1;
                }
            }
            if pixBits == 8 {
                self.external.c.memory.set(this.readBuf(), self.external.c.memory.get(this.readBuf()) << 8 | (pix & 255) as u32);
            } else {
                self.external.c.memory.set(this.readBuf(), self.external.c.memory.get(this.readBuf()) << pixBits | (pix & (1_i32 << pixBits) - 1) as u32);
            }
            self.external.c.memory.set(this.readBufLen(), self.external.c.memory.get(this.readBufLen()).wrapping_add(pixBits as u32));
            if eol != 0 && {
                k = (self.external.c.memory.get(this.readBufLen()) & 7) as i32;
                k != 0
            } {
                self.external.c.memory.set(this.readBuf(), self.external.c.memory.get(this.readBuf()) << 8 - k);
                self.external.c.memory.set(this.readBufLen(), self.external.c.memory.get(this.readBufLen()).wrapping_add((8 - k) as u32));
            }
            if !(self.external.c.memory.get(this.readBufLen()) < 8) {
                break;
            }
        }
    }

    fn JPXStream_init(&mut self, this: Ptr<JPXStream>, strA: Ptr<Stream>) {
        self.FilterStream_init(this.cast::<FilterStream>(), strA);
        self.external.c.memory.set(this.cast::<Stream>().class(), 94);
        let value = self.BufStream_new(self.external.c.memory.get(this.cast::<FilterStream>().str()), 3);
        self.external.c.memory.set(this.bufStr(), value);
        self.external.c.memory.set(this.decoded(), 0);
        self.external.c.memory.set(this.nComps(), 0);
        self.external.c.memory.set(this.bpc(), Ptr::null());
        self.external.c.memory.set(this.height(), 0);
        self.external.c.memory.set(this.width(), 0);
        self.external.c.memory.set(this.reduction(), 0);
        self.external.c.memory.set(this.haveCS(), 0);
        self.external.c.memory.set(this.palette().bpc(), Ptr::null());
        self.external.c.memory.set(this.palette().c(), Ptr::null());
        self.external.c.memory.set(this.havePalette(), 0);
        self.external.c.memory.set(this.compMap().comp(), Ptr::null());
        self.external.c.memory.set(this.compMap().type_(), Ptr::null());
        self.external.c.memory.set(this.compMap().pComp(), Ptr::null());
        self.external.c.memory.set(this.haveCompMap(), 0);
        self.external.c.memory.set(this.channelDefn().idx(), Ptr::null());
        self.external.c.memory.set(this.channelDefn().type_(), Ptr::null());
        self.external.c.memory.set(this.channelDefn().assoc(), Ptr::null());
        self.external.c.memory.set(this.haveChannelDefn(), 0);
        self.external.c.memory.set(this.img().tiles(), Ptr::null());
        self.external.c.memory.set(this.bitBuf(), 0);
        self.external.c.memory.set(this.bitBufLen(), 0);
        self.external.c.memory.set(this.bitBufSkip(), 0);
        self.external.c.memory.set(this.byteCount(), 0);
    }

    fn JPXStream_readBoxes(&mut self, this: Ptr<JPXStream>) -> u32 {
        let frame = self.external.c.memory.enter();
        let boxType = self.external.c.memory.local::<u32>(1);
        let boxLen = self.external.c.memory.local::<u32>(1);
        let dataLen = self.external.c.memory.local::<u32>(1);
        let w = self.external.c.memory.local::<u32>(1);
        let h = self.external.c.memory.local::<u32>(1);
        let n = self.external.c.memory.local::<u32>(1);
        let bpc1 = self.external.c.memory.local::<u32>(1);
        let compression = self.external.c.memory.local::<u32>(1);
        let unknownColorspace = self.external.c.memory.local::<u32>(1);
        let ipr = self.external.c.memory.local::<u32>(1);
        let mut result: u32 = 0;
        let mut haveCodestream: i32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        self.external.c.memory.set(this.haveImgHdr(), 0);
        haveCodestream = 0;
        if self.Stream_lookChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>()) == 255 {
            let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(0, value, c!(b"Naked JPEG 2000 codestream, missing JP2/JPX wrapper"), &[]);
            result = self.JPXStream_readCodestream(this, 0);
            if result as i32 == 2 {
                let result_2 = result;
                self.external.c.memory.leave(frame);
                return result_2;
            }
            self.external.c.memory.set(this.nComps(), self.external.c.memory.get(this.img().nComps()));
            let value_2 = self.gmallocn(self.external.c.memory.get(this.nComps()) as i32, 4).cast::<u32>();
            self.external.c.memory.set(this.bpc(), value_2);
            i = 0;
            while i < self.external.c.memory.get(this.nComps()) {
                self.external.c.memory.set(self.external.c.memory.get(this.bpc()).at(i), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(i).prec()));
                i = i.wrapping_add(1);
            }
            self.external.c.memory.set(this.width(), self.external.c.memory.get(this.img().xSize()).wrapping_sub(self.external.c.memory.get(this.img().xOffset())));
            self.external.c.memory.set(this.height(), self.external.c.memory.get(this.img().ySize()).wrapping_sub(self.external.c.memory.get(this.img().yOffset())));
            let result_3 = result;
            self.external.c.memory.leave(frame);
            return result_3;
        }
        while self.JPXStream_readBoxHdr(this, boxType, boxLen, dataLen) != 0 {
            match self.external.c.memory.get(boxType) {
                1785737832 => {

                }
                1768449138 => {
                    if self.JPXStream_readULong(this, h) == 0 || self.JPXStream_readULong(this, w) == 0 || self.JPXStream_readUWord(this, n) == 0 || self.JPXStream_readUByte(this, bpc1) == 0 || self.JPXStream_readUByte(this, compression) == 0 || self.JPXStream_readUByte(this, unknownColorspace) == 0 || self.JPXStream_readUByte(this, ipr) == 0 {
                        let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_3, c!(b"Unexpected EOF in JPX stream"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(compression) != 7 {
                        let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_4, c!(b"Unknown compression type in JPX stream"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    self.external.c.memory.set(this.height(), self.external.c.memory.get(h));
                    self.external.c.memory.set(this.width(), self.external.c.memory.get(w));
                    self.external.c.memory.set(this.nComps(), self.external.c.memory.get(n));
                    let value_5 = self.gmallocn(self.external.c.memory.get(this.nComps()) as i32, 4).cast::<u32>();
                    self.external.c.memory.set(this.bpc(), value_5);
                    i = 0;
                    while i < self.external.c.memory.get(this.nComps()) {
                        self.external.c.memory.set(self.external.c.memory.get(this.bpc()).at(i), self.external.c.memory.get(bpc1));
                        i = i.wrapping_add(1);
                    }
                    self.external.c.memory.set(this.haveImgHdr(), 1);
                }
                1651532643 => {
                    if self.external.c.memory.get(this.haveImgHdr()) == 0 {
                        let value_6 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_6, c!(b"Found bits per component box before image header box in JPX stream"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(dataLen) != self.external.c.memory.get(this.nComps()) {
                        let value_7 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_7, c!(b"Invalid bits per component box in JPX stream"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    i = 0;
                    while i < self.external.c.memory.get(this.nComps()) {
                        if self.JPXStream_readUByte(this, self.external.c.memory.get(this.bpc()).at(i)) == 0 {
                            let value_8 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_8, c!(b"Unexpected EOF in JPX stream"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        i = i.wrapping_add(1);
                    }
                }
                1668246642 => {
                    if self.JPXStream_readColorSpecBox(this, self.external.c.memory.get(dataLen)) == 0 {
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                }
                1885564018 => {
                    if self.JPXStream_readUWord(this, this.palette().nEntries()) == 0 || self.JPXStream_readUByte(this, this.palette().nComps()) == 0 {
                        let value_9 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_9, c!(b"Unexpected EOF in JPX stream"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    self.external.c.memory.set(this.havePalette(), 1);
                    let value_10 = self.gmallocn(self.external.c.memory.get(this.palette().nComps()) as i32, 4).cast::<u32>();
                    self.external.c.memory.set(this.palette().bpc(), value_10);
                    let value_11 = self.gmallocn(self.external.c.memory.get(this.palette().nEntries()).wrapping_mul(self.external.c.memory.get(this.palette().nComps())) as i32, 4).cast::<i32>();
                    self.external.c.memory.set(this.palette().c(), value_11);
                    i = 0;
                    while i < self.external.c.memory.get(this.palette().nComps()) {
                        if self.JPXStream_readUByte(this, self.external.c.memory.get(this.palette().bpc()).at(i)) == 0 {
                            let value_12 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_12, c!(b"Unexpected EOF in JPX stream"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        let place = self.external.c.memory.get(this.palette().bpc()).at(i);
                        self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(1));
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    while i < self.external.c.memory.get(this.palette().nEntries()) {
                        j = 0;
                        while j < self.external.c.memory.get(this.palette().nComps()) {
                            if self.JPXStream_readNBytes(this, ((self.external.c.memory.get(self.external.c.memory.get(this.palette().bpc()).at(j)) & 127).wrapping_add(7) >> 3) as i32, if self.external.c.memory.get(self.external.c.memory.get(this.palette().bpc()).at(j)) & 128 != 0 { 1 } else { 0 }, self.external.c.memory.get(this.palette().c()).at(i.wrapping_mul(self.external.c.memory.get(this.palette().nComps())).wrapping_add(j))) == 0 {
                                let value_13 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_13, c!(b"Unexpected EOF in JPX stream"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            j = j.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                }
                1668112752 => {
                    self.external.c.memory.set(this.haveCompMap(), 1);
                    self.external.c.memory.set(this.compMap().nChannels(), self.external.c.memory.get(dataLen) / 4);
                    let value_14 = self.gmallocn(self.external.c.memory.get(this.compMap().nChannels()) as i32, 4).cast::<u32>();
                    self.external.c.memory.set(this.compMap().comp(), value_14);
                    let value_15 = self.gmallocn(self.external.c.memory.get(this.compMap().nChannels()) as i32, 4).cast::<u32>();
                    self.external.c.memory.set(this.compMap().type_(), value_15);
                    let value_16 = self.gmallocn(self.external.c.memory.get(this.compMap().nChannels()) as i32, 4).cast::<u32>();
                    self.external.c.memory.set(this.compMap().pComp(), value_16);
                    i = 0;
                    while i < self.external.c.memory.get(this.compMap().nChannels()) {
                        if self.JPXStream_readUWord(this, self.external.c.memory.get(this.compMap().comp()).at(i)) == 0 || self.JPXStream_readUByte(this, self.external.c.memory.get(this.compMap().type_()).at(i)) == 0 || self.JPXStream_readUByte(this, self.external.c.memory.get(this.compMap().pComp()).at(i)) == 0 {
                            let value_17 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_17, c!(b"Unexpected EOF in JPX stream"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        i = i.wrapping_add(1);
                    }
                }
                1667523942 => {
                    if self.JPXStream_readUWord(this, this.channelDefn().nChannels()) == 0 {
                        let value_18 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_18, c!(b"Unexpected EOF in JPX stream"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    self.external.c.memory.set(this.haveChannelDefn(), 1);
                    let value_19 = self.gmallocn(self.external.c.memory.get(this.channelDefn().nChannels()) as i32, 4).cast::<u32>();
                    self.external.c.memory.set(this.channelDefn().idx(), value_19);
                    let value_20 = self.gmallocn(self.external.c.memory.get(this.channelDefn().nChannels()) as i32, 4).cast::<u32>();
                    self.external.c.memory.set(this.channelDefn().type_(), value_20);
                    let value_21 = self.gmallocn(self.external.c.memory.get(this.channelDefn().nChannels()) as i32, 4).cast::<u32>();
                    self.external.c.memory.set(this.channelDefn().assoc(), value_21);
                    i = 0;
                    while i < self.external.c.memory.get(this.channelDefn().nChannels()) {
                        if self.JPXStream_readUWord(this, self.external.c.memory.get(this.channelDefn().idx()).at(i)) == 0 || self.JPXStream_readUWord(this, self.external.c.memory.get(this.channelDefn().type_()).at(i)) == 0 || self.JPXStream_readUWord(this, self.external.c.memory.get(this.channelDefn().assoc()).at(i)) == 0 {
                            let value_22 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_22, c!(b"Unexpected EOF in JPX stream"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        i = i.wrapping_add(1);
                    }
                }
                1785737827 => {
                    if self.external.c.memory.get(this.bpc()).is_null() {
                        let value_23 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_23, c!(b"JPX stream is missing the image header box"), &[]);
                    }
                    if self.external.c.memory.get(this.haveCS()) == 0 {
                        let value_24 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_24, c!(b"JPX stream has no supported color spec"), &[]);
                    }
                    result = self.JPXStream_readCodestream(this, self.external.c.memory.get(dataLen));
                    if result as i32 != 0 {
                        let result_4 = result;
                        self.external.c.memory.leave(frame);
                        return result_4;
                    }
                    haveCodestream = 1;
                }
                _ => {
                    if self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(dataLen)) != self.external.c.memory.get(dataLen) {
                        let value_25 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_25, c!(b"Unexpected EOF in JPX stream"), &[]);
                        let result_5 = if haveCodestream != 0 { 1 } else { 2 };
                        self.external.c.memory.leave(frame);
                        return result_5;
                    }
                }
            }
        }
        self.external.c.memory.leave(frame);
        0
    }

    fn JPXStream_readCodestream(&mut self, this: Ptr<JPXStream>, len: u32) -> u32 {
        let frame = self.external.c.memory.enter();
        let segType = self.external.c.memory.local::<i32>(1);
        let style = self.external.c.memory.local::<u32>(1);
        let progOrder = self.external.c.memory.local::<u32>(1);
        let nLayers = self.external.c.memory.local::<u32>(1);
        let multiComp = self.external.c.memory.local::<u32>(1);
        let nDecompLevels = self.external.c.memory.local::<u32>(1);
        let codeBlockW = self.external.c.memory.local::<u32>(1);
        let codeBlockH = self.external.c.memory.local::<u32>(1);
        let codeBlockStyle = self.external.c.memory.local::<u32>(1);
        let transform = self.external.c.memory.local::<u32>(1);
        let precinctSize = self.external.c.memory.local::<u32>(1);
        let segLen = self.external.c.memory.local::<u32>(1);
        let capabilities = self.external.c.memory.local::<u32>(1);
        let comp = self.external.c.memory.local::<u32>(1);
        let mut tile: Ptr<JPXTile> = Ptr::null();
        let mut tileComp: Ptr<JPXTileComp> = Ptr::null();
        let mut haveSIZ: i32 = 0;
        let mut haveCOD: i32 = 0;
        let mut haveQCD: i32 = 0;
        let mut haveSOT: i32 = 0;
        let mut ok: i32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut r: u32 = 0;
        haveSOT = 0;
        haveQCD = haveSOT;
        haveCOD = haveQCD;
        haveSIZ = haveCOD;
        loop {
            if self.JPXStream_readMarkerHdr(this, segType, segLen) == 0 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"Error in JPX codestream"), &[]);
                self.external.c.memory.leave(frame);
                return 2;
            }
            match self.external.c.memory.get(segType) {
                79 => {

                }
                81 => {
                    if haveSIZ != 0 {
                        let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_2, c!(b"Duplicate SIZ marker segment in JPX stream"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.JPXStream_readUWord(this, capabilities) == 0 || self.JPXStream_readULong(this, this.img().xSize()) == 0 || self.JPXStream_readULong(this, this.img().ySize()) == 0 || self.JPXStream_readULong(this, this.img().xOffset()) == 0 || self.JPXStream_readULong(this, this.img().yOffset()) == 0 || self.JPXStream_readULong(this, this.img().xTileSize()) == 0 || self.JPXStream_readULong(this, this.img().yTileSize()) == 0 || self.JPXStream_readULong(this, this.img().xTileOffset()) == 0 || self.JPXStream_readULong(this, this.img().yTileOffset()) == 0 || self.JPXStream_readUWord(this, this.img().nComps()) == 0 {
                        let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_3, c!(b"Error in JPX SIZ marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(this.haveImgHdr()) != 0 && self.external.c.memory.get(this.img().nComps()) != self.external.c.memory.get(this.nComps()) {
                        let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_4, c!(b"Different number of components in JPX SIZ marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(this.img().xSize()) == 0 || self.external.c.memory.get(this.img().ySize()) == 0 || self.external.c.memory.get(this.img().xOffset()) >= self.external.c.memory.get(this.img().xSize()) || self.external.c.memory.get(this.img().yOffset()) >= self.external.c.memory.get(this.img().ySize()) || self.external.c.memory.get(this.img().xTileSize()) == 0 || self.external.c.memory.get(this.img().yTileSize()) == 0 || self.external.c.memory.get(this.img().xTileOffset()) > self.external.c.memory.get(this.img().xOffset()) || self.external.c.memory.get(this.img().yTileOffset()) > self.external.c.memory.get(this.img().yOffset()) || self.external.c.memory.get(this.img().xTileSize()).wrapping_add(self.external.c.memory.get(this.img().xTileOffset())) <= self.external.c.memory.get(this.img().xOffset()) || self.external.c.memory.get(this.img().yTileSize()).wrapping_add(self.external.c.memory.get(this.img().yTileOffset())) <= self.external.c.memory.get(this.img().yOffset()) || self.external.c.memory.get(this.img().nComps()) == 0 {
                        let value_5 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_5, c!(b"Error in JPX SIZ marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    self.external.c.memory.set(this.img().xSizeR(), self.external.c.memory.get(this.img().xSize()).wrapping_add((1_i32 << self.external.c.memory.get(this.reduction())) as u32).wrapping_sub(1) >> self.external.c.memory.get(this.reduction()));
                    self.external.c.memory.set(this.img().ySizeR(), self.external.c.memory.get(this.img().ySize()).wrapping_add((1_i32 << self.external.c.memory.get(this.reduction())) as u32).wrapping_sub(1) >> self.external.c.memory.get(this.reduction()));
                    self.external.c.memory.set(this.img().xOffsetR(), self.external.c.memory.get(this.img().xOffset()).wrapping_add((1_i32 << self.external.c.memory.get(this.reduction())) as u32).wrapping_sub(1) >> self.external.c.memory.get(this.reduction()));
                    self.external.c.memory.set(this.img().yOffsetR(), self.external.c.memory.get(this.img().yOffset()).wrapping_add((1_i32 << self.external.c.memory.get(this.reduction())) as u32).wrapping_sub(1) >> self.external.c.memory.get(this.reduction()));
                    self.external.c.memory.set(this.img().nXTiles(), self.external.c.memory.get(this.img().xSize()).wrapping_sub(self.external.c.memory.get(this.img().xTileOffset())).wrapping_add(self.external.c.memory.get(this.img().xTileSize())).wrapping_sub(1) / self.external.c.memory.get(this.img().xTileSize()));
                    self.external.c.memory.set(this.img().nYTiles(), self.external.c.memory.get(this.img().ySize()).wrapping_sub(self.external.c.memory.get(this.img().yTileOffset())).wrapping_add(self.external.c.memory.get(this.img().yTileSize())).wrapping_sub(1) / self.external.c.memory.get(this.img().yTileSize()));
                    if self.external.c.memory.get(this.img().nXTiles()) <= 0 || self.external.c.memory.get(this.img().nYTiles()) <= 0 || self.external.c.memory.get(this.img().nXTiles()) >= 2147483647 / self.external.c.memory.get(this.img().nYTiles()) {
                        let value_6 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_6, c!(b"Bad tile count in JPX SIZ marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    let value_7 = self.gmallocn(self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) as i32, 72).cast::<JPXTile>();
                    self.external.c.memory.set(this.img().tiles(), value_7);
                    i = 0;
                    while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                        self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(i).init(), 0);
                        self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(i).nextTilePart(), 0);
                        self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(i).tileComps(), Ptr::null());
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                        let value_8 = self.gmallocn(self.external.c.memory.get(this.img().nComps()) as i32, 120).cast::<JPXTileComp>();
                        self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(i).tileComps(), value_8);
                        self.external.c.memory.set(comp, 0);
                        while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), Ptr::null());
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).data(), Ptr::null());
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).buf(), Ptr::null());
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels(), Ptr::null());
                            self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
                        }
                        i = i.wrapping_add(1);
                    }
                    self.external.c.memory.set(comp, 0);
                    while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                        if self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).prec()) == 0 || self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).hSep()) == 0 || self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).vSep()) == 0 {
                            let value_9 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_9, c!(b"Error in JPX SIZ marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).hSep()) == 0 || self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).vSep()) == 0 {
                            let value_10 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_10, c!(b"Error in JPX SIZ marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).sgned(), if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).prec()) & 128 != 0 { 1 } else { 0 });
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).prec(), (self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).prec()) & 127).wrapping_add(1));
                        i = 1;
                        while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                            self.external.c.memory.copy(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)), self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)));
                            i = i.wrapping_add(1);
                        }
                        self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
                    }
                    haveSIZ = 1;
                }
                82 => {
                    if haveSIZ == 0 {
                        let value_11 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_11, c!(b"JPX COD marker segment before SIZ segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.JPXStream_readUByte(this, style) == 0 || self.JPXStream_readUByte(this, progOrder) == 0 || self.JPXStream_readUWord(this, nLayers) == 0 || self.JPXStream_readUByte(this, multiComp) == 0 || self.JPXStream_readUByte(this, nDecompLevels) == 0 || self.JPXStream_readUByte(this, codeBlockW) == 0 || self.JPXStream_readUByte(this, codeBlockH) == 0 || self.JPXStream_readUByte(this, codeBlockStyle) == 0 || self.JPXStream_readUByte(this, transform) == 0 {
                        let value_12 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_12, c!(b"Error in JPX COD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(nDecompLevels) < 1 || self.external.c.memory.get(nDecompLevels) > 31 || self.external.c.memory.get(codeBlockW) > 8 || self.external.c.memory.get(codeBlockH) > 8 {
                        let value_13 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_13, c!(b"Error in JPX COD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    self.external.c.memory.set(codeBlockW, self.external.c.memory.get(codeBlockW).wrapping_add(2));
                    self.external.c.memory.set(codeBlockH, self.external.c.memory.get(codeBlockH).wrapping_add(2));
                    i = 0;
                    while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                        self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(i).progOrder(), self.external.c.memory.get(progOrder));
                        self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(i).nLayers(), self.external.c.memory.get(nLayers));
                        self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(i).multiComp(), self.external.c.memory.get(multiComp));
                        self.external.c.memory.set(comp, 0);
                        while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).style(), self.external.c.memory.get(style));
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).nDecompLevels(), self.external.c.memory.get(nDecompLevels));
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).codeBlockW(), self.external.c.memory.get(codeBlockW));
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).codeBlockH(), self.external.c.memory.get(codeBlockH));
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).codeBlockStyle(), self.external.c.memory.get(codeBlockStyle));
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).transform(), self.external.c.memory.get(transform));
                            let value_14 = self.gmallocn(self.external.c.memory.get(nDecompLevels).wrapping_add(1) as i32, 104).cast::<JPXResLevel>();
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels(), value_14);
                            r = 0;
                            while r <= self.external.c.memory.get(nDecompLevels) {
                                self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precincts(), Ptr::null());
                                r = r.wrapping_add(1);
                            }
                            self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
                        }
                        i = i.wrapping_add(1);
                    }
                    r = 0;
                    while r <= self.external.c.memory.get(nDecompLevels) {
                        if self.external.c.memory.get(style) & 1 != 0 {
                            if self.JPXStream_readUByte(this, precinctSize) == 0 {
                                let value_15 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_15, c!(b"Error in JPX COD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            if r > 0 && (self.external.c.memory.get(precinctSize) & 15 == 0 || self.external.c.memory.get(precinctSize) & 240 == 0) {
                                let value_16 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_16, c!(b"Invalid precinct size in JPX COD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).resLevels()).at(r).precinctWidth(), self.external.c.memory.get(precinctSize) & 15);
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).resLevels()).at(r).precinctHeight(), self.external.c.memory.get(precinctSize) >> 4 & 15);
                        } else {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).resLevels()).at(r).precinctWidth(), 15);
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).resLevels()).at(r).precinctHeight(), 15);
                        }
                        r = r.wrapping_add(1);
                    }
                    i = 0;
                    while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                        self.external.c.memory.set(comp, 0);
                        while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                            if !(i == 0 && self.external.c.memory.get(comp) == 0) {
                                r = 0;
                                while r <= self.external.c.memory.get(nDecompLevels) {
                                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctWidth(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).resLevels()).at(r).precinctWidth()));
                                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctHeight(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).resLevels()).at(r).precinctHeight()));
                                    r = r.wrapping_add(1);
                                }
                            }
                            self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
                        }
                        i = i.wrapping_add(1);
                    }
                    haveCOD = 1;
                }
                83 => {
                    if haveCOD == 0 {
                        let value_17 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_17, c!(b"JPX COC marker segment before COD segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(this.img().nComps()) > 256 && self.JPXStream_readUWord(this, comp) == 0 || self.external.c.memory.get(this.img().nComps()) <= 256 && self.JPXStream_readUByte(this, comp) == 0 || self.external.c.memory.get(comp) >= self.external.c.memory.get(this.img().nComps()) || self.JPXStream_readUByte(this, style) == 0 || self.JPXStream_readUByte(this, nDecompLevels) == 0 || self.JPXStream_readUByte(this, codeBlockW) == 0 || self.JPXStream_readUByte(this, codeBlockH) == 0 || self.JPXStream_readUByte(this, codeBlockStyle) == 0 || self.JPXStream_readUByte(this, transform) == 0 {
                        let value_18 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_18, c!(b"Error in JPX COC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(nDecompLevels) < 1 || self.external.c.memory.get(nDecompLevels) > 31 || self.external.c.memory.get(codeBlockW) > 8 || self.external.c.memory.get(codeBlockH) > 8 {
                        let value_19 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_19, c!(b"Error in JPX COC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    self.external.c.memory.set(style, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).style()) & 4294967294 | self.external.c.memory.get(style) & 1);
                    self.external.c.memory.set(codeBlockW, self.external.c.memory.get(codeBlockW).wrapping_add(2));
                    self.external.c.memory.set(codeBlockH, self.external.c.memory.get(codeBlockH).wrapping_add(2));
                    i = 0;
                    while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).style(), self.external.c.memory.get(style));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).nDecompLevels(), self.external.c.memory.get(nDecompLevels));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).codeBlockW(), self.external.c.memory.get(codeBlockW));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).codeBlockH(), self.external.c.memory.get(codeBlockH));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).codeBlockStyle(), self.external.c.memory.get(codeBlockStyle));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).transform(), self.external.c.memory.get(transform));
                        let value_20 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).cast::<Void>(), self.external.c.memory.get(nDecompLevels).wrapping_add(1) as i32, 104).cast::<JPXResLevel>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels(), value_20);
                        r = 0;
                        while r <= self.external.c.memory.get(nDecompLevels) {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precincts(), Ptr::null());
                            r = r.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                    r = 0;
                    while r <= self.external.c.memory.get(nDecompLevels) {
                        if self.external.c.memory.get(style) & 1 != 0 {
                            if self.JPXStream_readUByte(this, precinctSize) == 0 {
                                let value_21 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_21, c!(b"Error in JPX COD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            if r > 0 && (self.external.c.memory.get(precinctSize) & 15 == 0 || self.external.c.memory.get(precinctSize) & 240 == 0) {
                                let value_22 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_22, c!(b"Invalid precinct size in JPX COD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctWidth(), self.external.c.memory.get(precinctSize) & 15);
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctHeight(), self.external.c.memory.get(precinctSize) >> 4 & 15);
                        } else {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctWidth(), 15);
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctHeight(), 15);
                        }
                        r = r.wrapping_add(1);
                    }
                    i = 1;
                    while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                        r = 0;
                        while r <= self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).nDecompLevels()) {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctWidth(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctWidth()));
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctHeight(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctHeight()));
                            r = r.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                }
                92 => {
                    if haveSIZ == 0 {
                        let value_23 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_23, c!(b"JPX QCD marker segment before SIZ segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantStyle()) == 0 {
                        let value_24 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_24, c!(b"Error in JPX QCD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantStyle()) & 31 == 0 {
                        if self.external.c.memory.get(segLen) <= 3 {
                            let value_25 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_25, c!(b"Error in JPX QCD marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps(), self.external.c.memory.get(segLen).wrapping_sub(3));
                        let value_26 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps(), value_26);
                        i = 0;
                        while i < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps()) {
                            if self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps()).at(i)) == 0 {
                                let value_27 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_27, c!(b"Error in JPX QCD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantStyle()) & 31 == 1 {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps(), 1);
                        let value_28 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps(), value_28);
                        if self.JPXStream_readUWord(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps())) == 0 {
                            let value_29 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_29, c!(b"Error in JPX QCD marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                    } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantStyle()) & 31 == 2 {
                        if self.external.c.memory.get(segLen) < 5 {
                            let value_30 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_30, c!(b"Error in JPX QCD marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps(), self.external.c.memory.get(segLen).wrapping_sub(3) / 2);
                        let value_31 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps(), value_31);
                        i = 0;
                        while i < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps()) {
                            if self.JPXStream_readUWord(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps()).at(i)) == 0 {
                                let value_32 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_32, c!(b"Error in JPX QCD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else {
                        let value_33 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_33, c!(b"Error in JPX QCD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    i = 0;
                    while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                        self.external.c.memory.set(comp, 0);
                        while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                            if !(i == 0 && self.external.c.memory.get(comp) == 0) {
                                self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantStyle(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantStyle()));
                                self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps()));
                                let value_34 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps()) as i32, 4).cast::<u32>();
                                self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_34);
                                j = 0;
                                while j < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).nQuantSteps()) {
                                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).at(j), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).quantSteps()).at(j)));
                                    j = j.wrapping_add(1);
                                }
                            }
                            self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
                        }
                        i = i.wrapping_add(1);
                    }
                    haveQCD = 1;
                }
                93 => {
                    if haveQCD == 0 {
                        let value_35 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_35, c!(b"JPX QCC marker segment before QCD segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(this.img().nComps()) > 256 && self.JPXStream_readUWord(this, comp) == 0 || self.external.c.memory.get(this.img().nComps()) <= 256 && self.JPXStream_readUByte(this, comp) == 0 || self.external.c.memory.get(comp) >= self.external.c.memory.get(this.img().nComps()) || self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()) == 0 {
                        let value_36 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_36, c!(b"Error in JPX QCC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()) & 31 == 0 {
                        if self.external.c.memory.get(segLen) <= (if self.external.c.memory.get(this.img().nComps()) > 256 { 5 } else { 4 }) {
                            let value_37 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_37, c!(b"Error in JPX QCC marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), self.external.c.memory.get(segLen).wrapping_sub((if self.external.c.memory.get(this.img().nComps()) > 256 { 5 } else { 4 }) as u32));
                        let value_38 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_38);
                        i = 0;
                        while i < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) {
                            if self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).at(i)) == 0 {
                                let value_39 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_39, c!(b"Error in JPX QCC marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()) & 31 == 1 {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), 1);
                        let value_40 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_40);
                        if self.JPXStream_readUWord(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps())) == 0 {
                            let value_41 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_41, c!(b"Error in JPX QCC marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                    } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()) & 31 == 2 {
                        if self.external.c.memory.get(segLen) < (if self.external.c.memory.get(this.img().nComps()) > 256 { 5_u32 } else { 4 }).wrapping_add(2) {
                            let value_42 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_42, c!(b"Error in JPX QCC marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 2;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), self.external.c.memory.get(segLen).wrapping_sub((if self.external.c.memory.get(this.img().nComps()) > 256 { 5 } else { 4 }) as u32) / 2);
                        let value_43 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_43);
                        i = 0;
                        while i < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) {
                            if self.JPXStream_readUWord(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).at(i)) == 0 {
                                let value_44 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_44, c!(b"Error in JPX QCD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 2;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else {
                        let value_45 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_45, c!(b"Error in JPX QCC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                    i = 1;
                    while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantStyle(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()));
                        let value_46 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_46);
                        j = 0;
                        while j < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(i).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).at(j), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).at(j)));
                            j = j.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                }
                94 => {
                    self.c_error(6, -1, c!(b"got a JPX RGN segment"), &[]);
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_47 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_47, c!(b"Error in JPX RGN marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                }
                95 => {
                    self.c_error(6, -1, c!(b"got a JPX POC segment"), &[]);
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_48 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_48, c!(b"Error in JPX POC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                }
                96 => {
                    self.c_error(6, -1, c!(b"Got a JPX PPM segment"), &[]);
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_49 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_49, c!(b"Error in JPX PPM marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                }
                85 => {
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_50 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_50, c!(b"Error in JPX TLM marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                }
                87 => {
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_51 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_51, c!(b"Error in JPX PLM marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                }
                99 => {
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_52 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_52, c!(b"Error in JPX CRG marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                }
                100 => {
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_53 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_53, c!(b"Error in JPX COM marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 2;
                    }
                }
                144 => {
                    haveSOT = 1;
                }
                _ => {
                    let value_54 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_54, c!(b"Unknown marker segment {0:02x} in JPX stream"), &[self.external.c.memory.get(segType).into()]);
                    if self.external.c.memory.get(segLen) > 2 {
                        self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2));
                    }
                }
            }
            if haveSOT != 0 {
                break;
            }
        }
        if haveSIZ == 0 {
            let value_55 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_55, c!(b"Missing SIZ marker segment in JPX stream"), &[]);
            self.external.c.memory.leave(frame);
            return 2;
        }
        if haveCOD == 0 {
            let value_56 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_56, c!(b"Missing COD marker segment in JPX stream"), &[]);
            self.external.c.memory.leave(frame);
            return 2;
        }
        if haveQCD == 0 {
            let value_57 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_57, c!(b"Missing QCD marker segment in JPX stream"), &[]);
            self.external.c.memory.leave(frame);
            return 2;
        }
        ok = 1;
        while true {
            if self.JPXStream_readTilePart(this) == 0 {
                ok = 0;
                break;
            }
            if self.JPXStream_readMarkerHdr(this, segType, segLen) == 0 {
                let value_58 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_58, c!(b"Error in JPX codestream"), &[]);
                ok = 0;
                break;
            }
            if self.external.c.memory.get(segType) != 144 {
                break;
            }
        }
        if self.external.c.memory.get(segType) != 217 {
            let value_59 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_59, c!(b"Missing EOC marker in JPX codestream"), &[]);
            ok = 0;
        }
        i = 0;
        while i < self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) {
            tile = self.external.c.memory.get(this.img().tiles()).at(i);
            if self.external.c.memory.get(tile.init()) == 0 {
                let value_60 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_60, c!(b"Uninitialized tile in JPX codestream"), &[]);
                self.external.c.memory.leave(frame);
                return 2;
            }
            self.external.c.memory.set(comp, 0);
            while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                tileComp = self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(comp));
                self.JPXStream_inverseTransform(this, tileComp);
                self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
            }
            if self.JPXStream_inverseMultiCompAndDC(this, tile) == 0 {
                self.external.c.memory.leave(frame);
                return 2;
            }
            i = i.wrapping_add(1);
        }
        let result = if ok != 0 { 0 } else { 1 };
        self.external.c.memory.leave(frame);
        result
    }

    fn JPXStream_readBoxHdr(&mut self, this: Ptr<JPXStream>, boxType: Ptr<u32>, boxLen: Ptr<u32>, dataLen: Ptr<u32>) -> i32 {
        let frame = self.external.c.memory.enter();
        let len = self.external.c.memory.local::<u32>(1);
        let lenH = self.external.c.memory.local::<u32>(1);
        if self.JPXStream_readULong(this, len) == 0 || self.JPXStream_readULong(this, boxType) == 0 {
            self.external.c.memory.leave(frame);
            return 0;
        }
        if self.external.c.memory.get(len) == 1 {
            if self.JPXStream_readULong(this, lenH) == 0 || self.JPXStream_readULong(this, len) == 0 {
                self.external.c.memory.leave(frame);
                return 0;
            }
            if self.external.c.memory.get(lenH) != 0 {
                let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value, c!(b"JPX stream contains a box larger than 2^32 bytes"), &[]);
                self.external.c.memory.leave(frame);
                return 0;
            }
            self.external.c.memory.set(boxLen, self.external.c.memory.get(len));
            self.external.c.memory.set(dataLen, self.external.c.memory.get(len).wrapping_sub(16));
        } else if self.external.c.memory.get(len) == 0 {
            self.external.c.memory.set(boxLen, 0);
            self.external.c.memory.set(dataLen, 0);
        } else {
            self.external.c.memory.set(boxLen, self.external.c.memory.get(len));
            self.external.c.memory.set(dataLen, self.external.c.memory.get(len).wrapping_sub(8));
        }
        self.external.c.memory.leave(frame);
        1
    }

    fn JPXStream_readULong(&mut self, this: Ptr<JPXStream>, x: Ptr<u32>) -> i32 {
        let mut c0: i32 = 0;
        let mut c1: i32 = 0;
        let mut c2: i32 = 0;
        let mut c3: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
        if c0 == -1 || {
            c1 = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
            c1 == -1
        } || {
            c2 = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
            c2 == -1
        } || {
            c3 = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
            c3 == -1
        } {
            return 0;
        }
        self.external.c.memory.set(x, (c0 << 24 | c1 << 16 | c2 << 8 | c3) as u32);
        1
    }

    fn JPXStream_readUWord(&mut self, this: Ptr<JPXStream>, x: Ptr<u32>) -> i32 {
        let mut c0: i32 = 0;
        let mut c1: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
        if c0 == -1 || {
            c1 = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
            c1 == -1
        } {
            return 0;
        }
        self.external.c.memory.set(x, (c0 << 8 | c1) as u32);
        1
    }

    fn JPXStream_readUByte(&mut self, this: Ptr<JPXStream>, x: Ptr<u32>) -> i32 {
        let mut c0: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
        if c0 == -1 {
            return 0;
        }
        self.external.c.memory.set(x, c0 as u32);
        1
    }

    fn JPXStream_readColorSpecBox(&mut self, this: Ptr<JPXStream>, dataLen: u32) -> i32 {
        let frame = self.external.c.memory.enter();
        let newCS = self.external.c.memory.local::<JPXColorSpec>(1);
        let csApprox = self.external.c.memory.local::<u32>(1);
        let csEnum = self.external.c.memory.local::<u32>(1);
        let mut ok: i32 = 0;
        ok = 0;
        'err: {
            if self.JPXStream_readUByte(this, newCS.meth()) == 0 || self.JPXStream_readByte(this, newCS.prec()) == 0 || self.JPXStream_readUByte(this, csApprox) == 0 {
                break 'err;
            }
            match self.external.c.memory.get(newCS.meth()) {
                1 => {
                    if self.JPXStream_readULong(this, csEnum) == 0 {
                        break 'err;
                    }
                    self.external.c.memory.set(newCS.either().enumerated().type_(), self.external.c.memory.get(csEnum));
                    match self.external.c.memory.get(newCS.either().enumerated().type_()) as i32 {
                        0 => {
                            ok = 1;
                        }
                        1 => {
                            ok = 1;
                        }
                        2 => {
                            ok = 1;
                        }
                        3 => {
                            ok = 1;
                        }
                        4 => {
                            ok = 1;
                        }
                        5 => {
                            ok = 1;
                        }
                        6 => {
                            ok = 1;
                        }
                        7 => {
                            ok = 1;
                        }
                        8 => {
                            if dataLen == 35 {
                                if self.JPXStream_readULong(this, newCS.either().enumerated().either().cieLab().rl()) == 0 || self.JPXStream_readULong(this, newCS.either().enumerated().either().cieLab().ol()) == 0 || self.JPXStream_readULong(this, newCS.either().enumerated().either().cieLab().ra()) == 0 || self.JPXStream_readULong(this, newCS.either().enumerated().either().cieLab().oa()) == 0 || self.JPXStream_readULong(this, newCS.either().enumerated().either().cieLab().rb()) == 0 || self.JPXStream_readULong(this, newCS.either().enumerated().either().cieLab().ob()) == 0 || self.JPXStream_readULong(this, newCS.either().enumerated().either().cieLab().il()) == 0 {
                                    break 'err;
                                }
                            } else if dataLen == 7 {
                                self.external.c.memory.set(newCS.either().enumerated().either().cieLab().rl(), 100);
                                self.external.c.memory.set(newCS.either().enumerated().either().cieLab().ol(), 0);
                                self.external.c.memory.set(newCS.either().enumerated().either().cieLab().ra(), 255);
                                self.external.c.memory.set(newCS.either().enumerated().either().cieLab().oa(), 128);
                                self.external.c.memory.set(newCS.either().enumerated().either().cieLab().rb(), 255);
                                self.external.c.memory.set(newCS.either().enumerated().either().cieLab().ob(), 96);
                                self.external.c.memory.set(newCS.either().enumerated().either().cieLab().il(), 4470064);
                            } else {
                                break 'err;
                            }
                            ok = 1;
                        }
                        9 => {
                            ok = 1;
                        }
                        10 => {
                            ok = 1;
                        }
                        11 => {
                            ok = 1;
                        }
                        12 => {
                            break 'err;
                        }
                        13 => {
                            ok = 1;
                        }
                        14 => {
                            ok = 1;
                        }
                        15 => {
                            ok = 1;
                        }
                        16 => {
                            ok = 1;
                        }
                        17 => {
                            ok = 1;
                        }
                        _ => {
                            break 'err;
                        }
                    }
                }
                2 | 3 | 4 => {
                    if dataLen > 3 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), dataLen.wrapping_sub(3)) != dataLen.wrapping_sub(3) {
                        break 'err;
                    }
                }
                _ => {}
            }
            if ok != 0 && (self.external.c.memory.get(this.haveCS()) == 0 || self.external.c.memory.get(newCS.prec()) > self.external.c.memory.get(this.cs().prec())) {
                self.external.c.memory.copy(this.cs(), newCS);
                self.external.c.memory.set(this.haveCS(), 1);
            }
            self.external.c.memory.leave(frame);
            return 1;
        }
        let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value, c!(b"Error in JPX color spec"), &[]);
        self.external.c.memory.leave(frame);
        0
    }

    fn JPXStream_readNBytes(&mut self, this: Ptr<JPXStream>, nBytes: i32, signd: i32, x: Ptr<i32>) -> i32 {
        let mut y: i32 = 0;
        let mut c: i32 = 0;
        let mut i: i32 = 0;
        y = 0;
        i = 0;
        while i < nBytes {
            c = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
            if c == -1 {
                return 0;
            }
            y = (y << 8) + c;
            i += 1;
        }
        if signd != 0 {
            if y & 1_i32 << 8 * nBytes - 1 != 0 {
                y |= -1_i32 << 8 * nBytes;
            }
        }
        self.external.c.memory.set(x, y);
        1
    }

    fn JPXStream_readMarkerHdr(&mut self, this: Ptr<JPXStream>, segType: Ptr<i32>, segLen: Ptr<u32>) -> i32 {
        let mut c: i32 = 0;
        loop {
            loop {
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
                if c == -1 {
                    return 0;
                }
                if c == 255 {
                    break;
                }
            }
            loop {
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
                if c == -1 {
                    return 0;
                }
                if c != 255 {
                    break;
                }
            }
            if c != 0 {
                break;
            }
        }
        self.external.c.memory.set(segType, c);
        if c >= 48 && c <= 63 || c == 79 || c == 146 || c == 147 || c == 217 {
            self.external.c.memory.set(segLen, 0);
            return 1;
        }
        self.JPXStream_readUWord(this, segLen)
    }

    fn JPXStream_readTilePart(&mut self, this: Ptr<JPXStream>) -> i32 {
        let frame = self.external.c.memory.enter();
        let tileIdx = self.external.c.memory.local::<u32>(1);
        let tilePartLen = self.external.c.memory.local::<u32>(1);
        let tilePartIdx = self.external.c.memory.local::<u32>(1);
        let nTileParts = self.external.c.memory.local::<u32>(1);
        let style = self.external.c.memory.local::<u32>(1);
        let progOrder = self.external.c.memory.local::<u32>(1);
        let nLayers = self.external.c.memory.local::<u32>(1);
        let multiComp = self.external.c.memory.local::<u32>(1);
        let nDecompLevels = self.external.c.memory.local::<u32>(1);
        let codeBlockW = self.external.c.memory.local::<u32>(1);
        let codeBlockH = self.external.c.memory.local::<u32>(1);
        let codeBlockStyle = self.external.c.memory.local::<u32>(1);
        let transform = self.external.c.memory.local::<u32>(1);
        let precinctSize = self.external.c.memory.local::<u32>(1);
        let comp = self.external.c.memory.local::<u32>(1);
        let segLen = self.external.c.memory.local::<u32>(1);
        let segType = self.external.c.memory.local::<i32>(1);
        let mut tile: Ptr<JPXTile> = Ptr::null();
        let mut tileComp: Ptr<JPXTileComp> = Ptr::null();
        let mut resLevel: Ptr<JPXResLevel> = Ptr::null();
        let mut precinct: Ptr<JPXPrecinct> = Ptr::null();
        let mut subband: Ptr<JPXSubband> = Ptr::null();
        let mut cb: Ptr<JPXCodeBlock> = Ptr::null();
        let mut sbCoeffs: Ptr<i32> = Ptr::null();
        let mut haveSOD: i32 = 0;
        let mut tilePartToEOC: i32 = 0;
        let mut qStyle: u32 = 0;
        let mut px0: u32 = 0;
        let mut py0: u32 = 0;
        let mut px1: u32 = 0;
        let mut py1: u32 = 0;
        let mut preCol0: u32 = 0;
        let mut preCol1: u32 = 0;
        let mut preRow0: u32 = 0;
        let mut preRow1: u32 = 0;
        let mut preCol: u32 = 0;
        let mut preRow: u32 = 0;
        let mut cbCol0: u32 = 0;
        let mut cbCol1: u32 = 0;
        let mut cbRow0: u32 = 0;
        let mut cbRow1: u32 = 0;
        let mut cbX: u32 = 0;
        let mut cbY: u32 = 0;
        let mut n: u32 = 0;
        let mut nSBs: u32 = 0;
        let mut nx: u32 = 0;
        let mut ny: u32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut k: u32 = 0;
        let mut r: u32 = 0;
        let mut pre: u32 = 0;
        let mut sb: u32 = 0;
        let mut cbi: u32 = 0;
        let mut cbj: u32 = 0;
        let mut level: i32 = 0;
        if self.JPXStream_readUWord(this, tileIdx) == 0 || self.JPXStream_readULong(this, tilePartLen) == 0 || self.JPXStream_readUByte(this, tilePartIdx) == 0 || self.JPXStream_readUByte(this, nTileParts) == 0 {
            let value = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value, c!(b"Error in JPX SOT marker segment"), &[]);
            self.external.c.memory.leave(frame);
            return 0;
        }
        if self.external.c.memory.get(tileIdx) >= self.external.c.memory.get(this.img().nXTiles()).wrapping_mul(self.external.c.memory.get(this.img().nYTiles())) || self.external.c.memory.get(tilePartIdx) != self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).nextTilePart()) || self.external.c.memory.get(tilePartIdx) > 0 && self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).init()) == 0 || self.external.c.memory.get(tilePartIdx) == 0 && self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).init()) != 0 {
            let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
            self.c_error(1, value_2, c!(b"Weird tile-part header in JPX stream"), &[]);
            self.external.c.memory.leave(frame);
            return 0;
        }
        let place = self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).nextTilePart();
        self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(1));
        tilePartToEOC = i32::from(self.external.c.memory.get(tilePartLen) == 0);
        self.external.c.memory.set(tilePartLen, self.external.c.memory.get(tilePartLen).wrapping_sub(12));
        haveSOD = 0;
        loop {
            if self.JPXStream_readMarkerHdr(this, segType, segLen) == 0 {
                let value_3 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_3, c!(b"Error in JPX tile-part codestream"), &[]);
                self.external.c.memory.leave(frame);
                return 0;
            }
            self.external.c.memory.set(tilePartLen, self.external.c.memory.get(tilePartLen).wrapping_sub(2_u32.wrapping_add(self.external.c.memory.get(segLen))));
            'select: {
                let entry = match self.external.c.memory.get(segType) {
                    82 => 0,
                    83 => 1,
                    92 => 2,
                    93 => 3,
                    94 => 4,
                    95 => 5,
                    97 => 6,
                    88 => 7,
                    100 => 8,
                    147 => 9,
                    _ => 10,
                };
                if entry <= 0 {
                    if self.external.c.memory.get(tilePartIdx) != 0 {
                        let value_4 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_4, c!(b"Extraneous JPX COD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    if self.JPXStream_readUByte(this, style) == 0 || self.JPXStream_readUByte(this, progOrder) == 0 || self.JPXStream_readUWord(this, nLayers) == 0 || self.JPXStream_readUByte(this, multiComp) == 0 || self.JPXStream_readUByte(this, nDecompLevels) == 0 || self.JPXStream_readUByte(this, codeBlockW) == 0 || self.JPXStream_readUByte(this, codeBlockH) == 0 || self.JPXStream_readUByte(this, codeBlockStyle) == 0 || self.JPXStream_readUByte(this, transform) == 0 {
                        let value_5 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_5, c!(b"Error in JPX COD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    if self.external.c.memory.get(nDecompLevels) < 1 || self.external.c.memory.get(nDecompLevels) > 31 || self.external.c.memory.get(codeBlockW) > 8 || self.external.c.memory.get(codeBlockH) > 8 {
                        let value_6 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_6, c!(b"Error in JPX COD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    self.external.c.memory.set(codeBlockW, self.external.c.memory.get(codeBlockW).wrapping_add(2));
                    self.external.c.memory.set(codeBlockH, self.external.c.memory.get(codeBlockH).wrapping_add(2));
                    self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).progOrder(), self.external.c.memory.get(progOrder));
                    self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).nLayers(), self.external.c.memory.get(nLayers));
                    self.external.c.memory.set(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).multiComp(), self.external.c.memory.get(multiComp));
                    self.external.c.memory.set(comp, 0);
                    while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).style(), self.external.c.memory.get(style));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nDecompLevels(), self.external.c.memory.get(nDecompLevels));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).codeBlockW(), self.external.c.memory.get(codeBlockW));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).codeBlockH(), self.external.c.memory.get(codeBlockH));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).codeBlockStyle(), self.external.c.memory.get(codeBlockStyle));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).transform(), self.external.c.memory.get(transform));
                        let value_7 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).cast::<Void>(), self.external.c.memory.get(nDecompLevels).wrapping_add(1) as i32, 104).cast::<JPXResLevel>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels(), value_7);
                        r = 0;
                        while r <= self.external.c.memory.get(nDecompLevels) {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precincts(), Ptr::null());
                            r = r.wrapping_add(1);
                        }
                        self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
                    }
                    r = 0;
                    while r <= self.external.c.memory.get(nDecompLevels) {
                        if self.external.c.memory.get(style) & 1 != 0 {
                            if self.JPXStream_readUByte(this, precinctSize) == 0 {
                                let value_8 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_8, c!(b"Error in JPX COD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 0;
                            }
                            if r > 0 && (self.external.c.memory.get(precinctSize) & 15 == 0 || self.external.c.memory.get(precinctSize) & 240 == 0) {
                                let value_9 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_9, c!(b"Invalid precinct size in JPX COD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 0;
                            }
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).resLevels()).at(r).precinctWidth(), self.external.c.memory.get(precinctSize) & 15);
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).resLevels()).at(r).precinctHeight(), self.external.c.memory.get(precinctSize) >> 4 & 15);
                        } else {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).resLevels()).at(r).precinctWidth(), 15);
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).resLevels()).at(r).precinctHeight(), 15);
                        }
                        r = r.wrapping_add(1);
                    }
                    self.external.c.memory.set(comp, 1);
                    while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                        r = 0;
                        while r <= self.external.c.memory.get(nDecompLevels) {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctWidth(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).resLevels()).at(r).precinctWidth()));
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctHeight(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).resLevels()).at(r).precinctHeight()));
                            r = r.wrapping_add(1);
                        }
                        self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
                    }
                    break 'select;
                }
                if entry <= 1 {
                    if self.external.c.memory.get(tilePartIdx) != 0 {
                        let value_10 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_10, c!(b"Extraneous JPX COC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    if self.external.c.memory.get(this.img().nComps()) > 256 && self.JPXStream_readUWord(this, comp) == 0 || self.external.c.memory.get(this.img().nComps()) <= 256 && self.JPXStream_readUByte(this, comp) == 0 || self.external.c.memory.get(comp) >= self.external.c.memory.get(this.img().nComps()) || self.JPXStream_readUByte(this, style) == 0 || self.JPXStream_readUByte(this, nDecompLevels) == 0 || self.JPXStream_readUByte(this, codeBlockW) == 0 || self.JPXStream_readUByte(this, codeBlockH) == 0 || self.JPXStream_readUByte(this, codeBlockStyle) == 0 || self.JPXStream_readUByte(this, transform) == 0 {
                        let value_11 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_11, c!(b"Error in JPX COC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    if self.external.c.memory.get(nDecompLevels) < 1 || self.external.c.memory.get(nDecompLevels) > 31 || self.external.c.memory.get(codeBlockW) > 8 || self.external.c.memory.get(codeBlockH) > 8 {
                        let value_12 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_12, c!(b"Error in JPX COC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).style(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).style()) & 4294967294 | self.external.c.memory.get(style) & 1);
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nDecompLevels(), self.external.c.memory.get(nDecompLevels));
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).codeBlockW(), self.external.c.memory.get(codeBlockW).wrapping_add(2));
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).codeBlockH(), self.external.c.memory.get(codeBlockH).wrapping_add(2));
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).codeBlockStyle(), self.external.c.memory.get(codeBlockStyle));
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).transform(), self.external.c.memory.get(transform));
                    let value_13 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).cast::<Void>(), self.external.c.memory.get(nDecompLevels).wrapping_add(1) as i32, 104).cast::<JPXResLevel>();
                    self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels(), value_13);
                    r = 0;
                    while r <= self.external.c.memory.get(nDecompLevels) {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precincts(), Ptr::null());
                        r = r.wrapping_add(1);
                    }
                    r = 0;
                    while r <= self.external.c.memory.get(nDecompLevels) {
                        if self.external.c.memory.get(style) & 1 != 0 {
                            if self.JPXStream_readUByte(this, precinctSize) == 0 {
                                let value_14 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_14, c!(b"Error in JPX COD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 0;
                            }
                            if r > 0 && (self.external.c.memory.get(precinctSize) & 15 == 0 || self.external.c.memory.get(precinctSize) & 240 == 0) {
                                let value_15 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_15, c!(b"Invalid precinct size in JPX COD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 0;
                            }
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctWidth(), self.external.c.memory.get(precinctSize) & 15);
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctHeight(), self.external.c.memory.get(precinctSize) >> 4 & 15);
                        } else {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctWidth(), 15);
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).resLevels()).at(r).precinctHeight(), 15);
                        }
                        r = r.wrapping_add(1);
                    }
                    break 'select;
                }
                if entry <= 2 {
                    if self.external.c.memory.get(tilePartIdx) != 0 {
                        let value_16 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_16, c!(b"Extraneous JPX QCD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    if self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantStyle()) == 0 {
                        let value_17 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_17, c!(b"Error in JPX QCD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantStyle()) & 31 == 0 {
                        if self.external.c.memory.get(segLen) <= 3 {
                            let value_18 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_18, c!(b"Error in JPX QCD marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 0;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps(), self.external.c.memory.get(segLen).wrapping_sub(3));
                        let value_19 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps(), value_19);
                        i = 0;
                        while i < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps()) {
                            if self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps()).at(i)) == 0 {
                                let value_20 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_20, c!(b"Error in JPX QCD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 0;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantStyle()) & 31 == 1 {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps(), 1);
                        let value_21 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps(), value_21);
                        if self.JPXStream_readUWord(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps())) == 0 {
                            let value_22 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_22, c!(b"Error in JPX QCD marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 0;
                        }
                    } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantStyle()) & 31 == 2 {
                        if self.external.c.memory.get(segLen) < 5 {
                            let value_23 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_23, c!(b"Error in JPX QCD marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 0;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps(), self.external.c.memory.get(segLen).wrapping_sub(3) / 2);
                        let value_24 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps(), value_24);
                        i = 0;
                        while i < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps()) {
                            if self.JPXStream_readUWord(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps()).at(i)) == 0 {
                                let value_25 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_25, c!(b"Error in JPX QCD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 0;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else {
                        let value_26 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_26, c!(b"Error in JPX QCD marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    self.external.c.memory.set(comp, 1);
                    while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantStyle(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantStyle()));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps()));
                        let value_27 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_27);
                        j = 0;
                        while j < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).nQuantSteps()) {
                            self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).at(j), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).quantSteps()).at(j)));
                            j = j.wrapping_add(1);
                        }
                        self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
                    }
                    break 'select;
                }
                if entry <= 3 {
                    if self.external.c.memory.get(tilePartIdx) != 0 {
                        let value_28 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_28, c!(b"Extraneous JPX QCC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    if self.external.c.memory.get(this.img().nComps()) > 256 && self.JPXStream_readUWord(this, comp) == 0 || self.external.c.memory.get(this.img().nComps()) <= 256 && self.JPXStream_readUByte(this, comp) == 0 || self.external.c.memory.get(comp) >= self.external.c.memory.get(this.img().nComps()) || self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()) == 0 {
                        let value_29 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_29, c!(b"Error in JPX QCC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()) & 31 == 0 {
                        if self.external.c.memory.get(segLen) <= (if self.external.c.memory.get(this.img().nComps()) > 256 { 5 } else { 4 }) {
                            let value_30 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_30, c!(b"Error in JPX QCC marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 0;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), self.external.c.memory.get(segLen).wrapping_sub((if self.external.c.memory.get(this.img().nComps()) > 256 { 5 } else { 4 }) as u32));
                        let value_31 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_31);
                        i = 0;
                        while i < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) {
                            if self.JPXStream_readUByte(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).at(i)) == 0 {
                                let value_32 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_32, c!(b"Error in JPX QCC marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 0;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()) & 31 == 1 {
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), 1);
                        let value_33 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_33);
                        if self.JPXStream_readUWord(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps())) == 0 {
                            let value_34 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_34, c!(b"Error in JPX QCC marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 0;
                        }
                    } else if self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantStyle()) & 31 == 2 {
                        if self.external.c.memory.get(segLen) < (if self.external.c.memory.get(this.img().nComps()) > 256 { 5_u32 } else { 4 }).wrapping_add(2) {
                            let value_35 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(1, value_35, c!(b"Error in JPX QCC marker segment"), &[]);
                            self.external.c.memory.leave(frame);
                            return 0;
                        }
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps(), self.external.c.memory.get(segLen).wrapping_sub((if self.external.c.memory.get(this.img().nComps()) > 256 { 5 } else { 4 }) as u32) / 2);
                        let value_36 = self.greallocn(self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) as i32, 4).cast::<u32>();
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps(), value_36);
                        i = 0;
                        while i < self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).nQuantSteps()) {
                            if self.JPXStream_readUWord(this, self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp)).quantSteps()).at(i)) == 0 {
                                let value_37 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                                self.c_error(1, value_37, c!(b"Error in JPX QCD marker segment"), &[]);
                                self.external.c.memory.leave(frame);
                                return 0;
                            }
                            i = i.wrapping_add(1);
                        }
                    } else {
                        let value_38 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_38, c!(b"Error in JPX QCC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    break 'select;
                }
                if entry <= 4 {
                    if self.external.c.memory.get(tilePartIdx) != 0 {
                        let value_39 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_39, c!(b"Extraneous JPX RGN marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    self.c_error(6, -1, c!(b"Got a JPX RGN segment"), &[]);
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_40 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_40, c!(b"Error in JPX RGN marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    break 'select;
                }
                if entry <= 5 {
                    self.c_error(6, -1, c!(b"Got a JPX POC segment"), &[]);
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_41 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_41, c!(b"Error in JPX POC marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    break 'select;
                }
                if entry <= 6 {
                    self.c_error(6, -1, c!(b"Got a JPX PPT segment"), &[]);
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_42 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_42, c!(b"Error in JPX PPT marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                }
                if entry <= 7 {
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_43 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_43, c!(b"Error in JPX PLT marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    break 'select;
                }
                if entry <= 8 {
                    if self.external.c.memory.get(segLen) > 2 && self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2)) != self.external.c.memory.get(segLen).wrapping_sub(2) {
                        let value_44 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                        self.c_error(1, value_44, c!(b"Error in JPX COM marker segment"), &[]);
                        self.external.c.memory.leave(frame);
                        return 0;
                    }
                    break 'select;
                }
                if entry <= 9 {
                    haveSOD = 1;
                    break 'select;
                }
                if entry <= 10 {
                    let value_45 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_45, c!(b"Unknown marker segment {0:02x} in JPX tile-part stream"), &[self.external.c.memory.get(segType).into()]);
                    if self.external.c.memory.get(segLen) > 2 {
                        self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(segLen).wrapping_sub(2));
                    }
                    break 'select;
                }
            }
            if haveSOD != 0 {
                break;
            }
        }
        self.external.c.memory.set(comp, 0);
        while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
            tileComp = self.external.c.memory.get(self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx)).tileComps()).at(self.external.c.memory.get(comp));
            qStyle = self.external.c.memory.get(tileComp.quantStyle()) & 31;
            if qStyle == 0 && self.external.c.memory.get(tileComp.nQuantSteps()) < 3_u32.wrapping_mul(self.external.c.memory.get(tileComp.nDecompLevels())).wrapping_add(1) || qStyle == 1 && self.external.c.memory.get(tileComp.nQuantSteps()) < 1 || qStyle == 2 && self.external.c.memory.get(tileComp.nQuantSteps()) < 3_u32.wrapping_mul(self.external.c.memory.get(tileComp.nDecompLevels())).wrapping_add(1) {
                let value_46 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                self.c_error(1, value_46, c!(b"Too few quant steps in JPX tile part"), &[]);
                self.external.c.memory.leave(frame);
                return 0;
            }
            self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
        }
        if self.external.c.memory.get(tilePartIdx) == 0 {
            tile = self.external.c.memory.get(this.img().tiles()).at(self.external.c.memory.get(tileIdx));
            i = self.external.c.memory.get(tileIdx) / self.external.c.memory.get(this.img().nXTiles());
            j = self.external.c.memory.get(tileIdx) % self.external.c.memory.get(this.img().nXTiles());
            let value_47 = self.external.c.memory.get(this.img().xTileOffset()).wrapping_add(j.wrapping_mul(self.external.c.memory.get(this.img().xTileSize())));
            self.external.c.memory.set(tile.x0(), value_47);
            if value_47 < self.external.c.memory.get(this.img().xOffset()) {
                self.external.c.memory.set(tile.x0(), self.external.c.memory.get(this.img().xOffset()));
            }
            let value_48 = self.external.c.memory.get(this.img().yTileOffset()).wrapping_add(i.wrapping_mul(self.external.c.memory.get(this.img().yTileSize())));
            self.external.c.memory.set(tile.y0(), value_48);
            if value_48 < self.external.c.memory.get(this.img().yOffset()) {
                self.external.c.memory.set(tile.y0(), self.external.c.memory.get(this.img().yOffset()));
            }
            let value_49 = self.external.c.memory.get(this.img().xTileOffset()).wrapping_add(j.wrapping_add(1).wrapping_mul(self.external.c.memory.get(this.img().xTileSize())));
            self.external.c.memory.set(tile.x1(), value_49);
            if value_49 > self.external.c.memory.get(this.img().xSize()) {
                self.external.c.memory.set(tile.x1(), self.external.c.memory.get(this.img().xSize()));
            }
            let value_50 = self.external.c.memory.get(this.img().yTileOffset()).wrapping_add(i.wrapping_add(1).wrapping_mul(self.external.c.memory.get(this.img().yTileSize())));
            self.external.c.memory.set(tile.y1(), value_50);
            if value_50 > self.external.c.memory.get(this.img().ySize()) {
                self.external.c.memory.set(tile.y1(), self.external.c.memory.get(this.img().ySize()));
            }
            self.external.c.memory.set(tile.comp(), 0);
            self.external.c.memory.set(tile.res(), 0);
            self.external.c.memory.set(tile.precinct(), 0);
            self.external.c.memory.set(tile.layer(), 0);
            self.external.c.memory.set(tile.done(), 0);
            self.external.c.memory.set(tile.maxNDecompLevels(), 0);
            self.external.c.memory.set(tile.maxNPrecincts(), 0);
            self.external.c.memory.set(comp, 0);
            while self.external.c.memory.get(comp) < self.external.c.memory.get(this.img().nComps()) {
                tileComp = self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(comp));
                if self.external.c.memory.get(tileComp.nDecompLevels()) > self.external.c.memory.get(tile.maxNDecompLevels()) {
                    self.external.c.memory.set(tile.maxNDecompLevels(), self.external.c.memory.get(tileComp.nDecompLevels()));
                }
                self.external.c.memory.set(tileComp.x0(), self.external.c.memory.get(tile.x0()).wrapping_add(self.external.c.memory.get(tileComp.hSep())).wrapping_sub(1) / self.external.c.memory.get(tileComp.hSep()));
                self.external.c.memory.set(tileComp.y0(), self.external.c.memory.get(tile.y0()).wrapping_add(self.external.c.memory.get(tileComp.vSep())).wrapping_sub(1) / self.external.c.memory.get(tileComp.vSep()));
                self.external.c.memory.set(tileComp.x1(), self.external.c.memory.get(tile.x1()).wrapping_add(self.external.c.memory.get(tileComp.hSep())).wrapping_sub(1) / self.external.c.memory.get(tileComp.hSep()));
                self.external.c.memory.set(tileComp.y1(), self.external.c.memory.get(tile.y1()).wrapping_add(self.external.c.memory.get(tileComp.vSep())).wrapping_sub(1) / self.external.c.memory.get(tileComp.vSep()));
                self.external.c.memory.set(tileComp.x0r(), self.external.c.memory.get(tileComp.x0()).wrapping_add((1_i32 << self.external.c.memory.get(this.reduction())) as u32).wrapping_sub(1) >> self.external.c.memory.get(this.reduction()));
                self.external.c.memory.set(tileComp.w(), (self.external.c.memory.get(tileComp.x1()).wrapping_add((1_i32 << self.external.c.memory.get(this.reduction())) as u32).wrapping_sub(1) >> self.external.c.memory.get(this.reduction())).wrapping_sub(self.external.c.memory.get(tileComp.x0r())));
                self.external.c.memory.set(tileComp.y0r(), self.external.c.memory.get(tileComp.y0()).wrapping_add((1_i32 << self.external.c.memory.get(this.reduction())) as u32).wrapping_sub(1) >> self.external.c.memory.get(this.reduction()));
                self.external.c.memory.set(tileComp.h(), (self.external.c.memory.get(tileComp.y1()).wrapping_add((1_i32 << self.external.c.memory.get(this.reduction())) as u32).wrapping_sub(1) >> self.external.c.memory.get(this.reduction())).wrapping_sub(self.external.c.memory.get(tileComp.y0r())));
                if self.external.c.memory.get(tileComp.w()) == 0 || self.external.c.memory.get(tileComp.h()) == 0 || self.external.c.memory.get(tileComp.w()) > 2147483647 / self.external.c.memory.get(tileComp.h()) {
                    let value_51 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                    self.c_error(1, value_51, c!(b"Invalid tile size or sample separation in JPX stream"), &[]);
                    self.external.c.memory.leave(frame);
                    return 0;
                }
                let value_52 = self.gmallocn(self.external.c.memory.get(tileComp.w()).wrapping_mul(self.external.c.memory.get(tileComp.h())) as i32, 4).cast::<i32>();
                self.external.c.memory.set(tileComp.data(), value_52);
                if self.external.c.memory.get(tileComp.x1()).wrapping_sub(self.external.c.memory.get(tileComp.x0())) > self.external.c.memory.get(tileComp.y1()).wrapping_sub(self.external.c.memory.get(tileComp.y0())) {
                    n = self.external.c.memory.get(tileComp.x1()).wrapping_sub(self.external.c.memory.get(tileComp.x0()));
                } else {
                    n = self.external.c.memory.get(tileComp.y1()).wrapping_sub(self.external.c.memory.get(tileComp.y0()));
                }
                let value_53 = self.gmallocn(n.wrapping_add(8) as i32, 4).cast::<i32>();
                self.external.c.memory.set(tileComp.buf(), value_53);
                r = 0;
                while r <= self.external.c.memory.get(tileComp.nDecompLevels()) {
                    resLevel = self.external.c.memory.get(tileComp.resLevels()).at(r);
                    self.external.c.memory.set(resLevel.x0(), self.external.c.memory.get(tileComp.x0()).wrapping_add((1_i32 << self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(r)) as u32).wrapping_sub(1) >> self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(r));
                    self.external.c.memory.set(resLevel.y0(), self.external.c.memory.get(tileComp.y0()).wrapping_add((1_i32 << self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(r)) as u32).wrapping_sub(1) >> self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(r));
                    self.external.c.memory.set(resLevel.x1(), self.external.c.memory.get(tileComp.x1()).wrapping_add((1_i32 << self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(r)) as u32).wrapping_sub(1) >> self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(r));
                    self.external.c.memory.set(resLevel.y1(), self.external.c.memory.get(tileComp.y1()).wrapping_add((1_i32 << self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(r)) as u32).wrapping_sub(1) >> self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(r));
                    self.external.c.memory.set(resLevel.codeBlockW(), if r == 0 { self.external.c.memory.get(resLevel.precinctWidth()) } else { self.external.c.memory.get(resLevel.precinctWidth()).wrapping_sub(1) });
                    if self.external.c.memory.get(resLevel.codeBlockW()) > self.external.c.memory.get(tileComp.codeBlockW()) {
                        self.external.c.memory.set(resLevel.codeBlockW(), self.external.c.memory.get(tileComp.codeBlockW()));
                    }
                    self.external.c.memory.set(resLevel.cbW(), (1_i32 << self.external.c.memory.get(resLevel.codeBlockW())) as u32);
                    self.external.c.memory.set(resLevel.codeBlockH(), if r == 0 { self.external.c.memory.get(resLevel.precinctHeight()) } else { self.external.c.memory.get(resLevel.precinctHeight()).wrapping_sub(1) });
                    if self.external.c.memory.get(resLevel.codeBlockH()) > self.external.c.memory.get(tileComp.codeBlockH()) {
                        self.external.c.memory.set(resLevel.codeBlockH(), self.external.c.memory.get(tileComp.codeBlockH()));
                    }
                    self.external.c.memory.set(resLevel.cbH(), (1_i32 << self.external.c.memory.get(resLevel.codeBlockH())) as u32);
                    self.external.c.memory.set(resLevel.empty(), i32::from(self.external.c.memory.get(resLevel.x0()) == self.external.c.memory.get(resLevel.x1()) || self.external.c.memory.get(resLevel.y0()) == self.external.c.memory.get(resLevel.y1())));
                    if r == 0 {
                        nSBs = 1;
                        self.external.c.memory.set(resLevel.bx0(), self.external.c.memory.get(resLevel.x0()));
                        self.external.c.memory.set(resLevel.by0(), self.external.c.memory.get(resLevel.y0()));
                        self.external.c.memory.set(resLevel.bx1(), self.external.c.memory.get(resLevel.x1()));
                        self.external.c.memory.set(resLevel.by1(), self.external.c.memory.get(resLevel.y1()));
                        self.external.c.memory.set(resLevel.empty(), i32::from(self.external.c.memory.get(resLevel.empty()) != 0 && (self.external.c.memory.get(resLevel.bx0()) == self.external.c.memory.get(resLevel.bx1()) || self.external.c.memory.get(resLevel.by0()) == self.external.c.memory.get(resLevel.by1()))));
                    } else {
                        nSBs = 3;
                        self.external.c.memory.set(resLevel.bx0(), self.external.c.memory.get(resLevel.x0()).wrapping_sub(1).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.by0(), self.external.c.memory.get(resLevel.y0()).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.bx1(), self.external.c.memory.get(resLevel.x1()).wrapping_sub(1).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.by1(), self.external.c.memory.get(resLevel.y1()).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.bx0().at(1), self.external.c.memory.get(resLevel.x0()).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.by0().at(1), self.external.c.memory.get(resLevel.y0()).wrapping_sub(1).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.bx1().at(1), self.external.c.memory.get(resLevel.x1()).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.by1().at(1), self.external.c.memory.get(resLevel.y1()).wrapping_sub(1).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.bx0().at(2), self.external.c.memory.get(resLevel.x0()).wrapping_sub(1).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.by0().at(2), self.external.c.memory.get(resLevel.y0()).wrapping_sub(1).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.bx1().at(2), self.external.c.memory.get(resLevel.x1()).wrapping_sub(1).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.by1().at(2), self.external.c.memory.get(resLevel.y1()).wrapping_sub(1).wrapping_add(2).wrapping_sub(1) >> 1);
                        self.external.c.memory.set(resLevel.empty(), i32::from(self.external.c.memory.get(resLevel.empty()) != 0 && (self.external.c.memory.get(resLevel.bx0()) == self.external.c.memory.get(resLevel.bx1()) || self.external.c.memory.get(resLevel.by0()) == self.external.c.memory.get(resLevel.by1())) && (self.external.c.memory.get(resLevel.bx0().at(1)) == self.external.c.memory.get(resLevel.bx1().at(1)) || self.external.c.memory.get(resLevel.by0().at(1)) == self.external.c.memory.get(resLevel.by1().at(1))) && (self.external.c.memory.get(resLevel.bx0().at(2)) == self.external.c.memory.get(resLevel.bx1().at(2)) || self.external.c.memory.get(resLevel.by0().at(2)) == self.external.c.memory.get(resLevel.by1().at(2)))));
                    }
                    preCol0 = self.external.c.memory.get(resLevel.x0()) >> self.external.c.memory.get(resLevel.precinctWidth());
                    preCol1 = self.external.c.memory.get(resLevel.x1()).wrapping_add((1_i32 << self.external.c.memory.get(resLevel.precinctWidth())) as u32).wrapping_sub(1) >> self.external.c.memory.get(resLevel.precinctWidth());
                    preRow0 = self.external.c.memory.get(resLevel.y0()) >> self.external.c.memory.get(resLevel.precinctHeight());
                    preRow1 = self.external.c.memory.get(resLevel.y1()).wrapping_add((1_i32 << self.external.c.memory.get(resLevel.precinctHeight())) as u32).wrapping_sub(1) >> self.external.c.memory.get(resLevel.precinctHeight());
                    self.external.c.memory.set(resLevel.nPrecincts(), preCol1.wrapping_sub(preCol0).wrapping_mul(preRow1.wrapping_sub(preRow0)));
                    let value_54 = self.gmallocn(self.external.c.memory.get(resLevel.nPrecincts()) as i32, 8).cast::<JPXPrecinct>();
                    self.external.c.memory.set(resLevel.precincts(), value_54);
                    if self.external.c.memory.get(resLevel.nPrecincts()) > self.external.c.memory.get(tile.maxNPrecincts()) {
                        self.external.c.memory.set(tile.maxNPrecincts(), self.external.c.memory.get(resLevel.nPrecincts()));
                    }
                    pre = 0;
                    while pre < self.external.c.memory.get(resLevel.nPrecincts()) {
                        self.external.c.memory.set(self.external.c.memory.get(resLevel.precincts()).at(pre).subbands(), Ptr::null());
                        pre = pre.wrapping_add(1);
                    }
                    precinct = self.external.c.memory.get(resLevel.precincts());
                    preRow = preRow0;
                    while preRow < preRow1 {
                        preCol = preCol0;
                        while preCol < preCol1 {
                            let value_55 = self.gmallocn(nSBs as i32, 40).cast::<JPXSubband>();
                            self.external.c.memory.set(precinct.subbands(), value_55);
                            sb = 0;
                            while sb < nSBs {
                                self.external.c.memory.set(self.external.c.memory.get(precinct.subbands()).at(sb).inclusion(), Ptr::null());
                                self.external.c.memory.set(self.external.c.memory.get(precinct.subbands()).at(sb).zeroBitPlane(), Ptr::null());
                                self.external.c.memory.set(self.external.c.memory.get(precinct.subbands()).at(sb).cbs(), Ptr::null());
                                sb = sb.wrapping_add(1);
                            }
                            sb = 0;
                            while sb < nSBs {
                                subband = self.external.c.memory.get(precinct.subbands()).at(sb);
                                if r == 0 {
                                    px0 = preCol << self.external.c.memory.get(resLevel.precinctWidth());
                                    px1 = preCol.wrapping_add(1) << self.external.c.memory.get(resLevel.precinctWidth());
                                    py0 = preRow << self.external.c.memory.get(resLevel.precinctHeight());
                                    py1 = preRow.wrapping_add(1) << self.external.c.memory.get(resLevel.precinctHeight());
                                } else {
                                    px0 = preCol << self.external.c.memory.get(resLevel.precinctWidth()).wrapping_sub(1);
                                    px1 = preCol.wrapping_add(1) << self.external.c.memory.get(resLevel.precinctWidth()).wrapping_sub(1);
                                    py0 = preRow << self.external.c.memory.get(resLevel.precinctHeight()).wrapping_sub(1);
                                    py1 = preRow.wrapping_add(1) << self.external.c.memory.get(resLevel.precinctHeight()).wrapping_sub(1);
                                }
                                if px0 < self.external.c.memory.get(resLevel.bx0().at(sb)) {
                                    px0 = self.external.c.memory.get(resLevel.bx0().at(sb));
                                }
                                if px1 > self.external.c.memory.get(resLevel.bx1().at(sb)) {
                                    px1 = self.external.c.memory.get(resLevel.bx1().at(sb));
                                }
                                if py0 < self.external.c.memory.get(resLevel.by0().at(sb)) {
                                    py0 = self.external.c.memory.get(resLevel.by0().at(sb));
                                }
                                if py1 > self.external.c.memory.get(resLevel.by1().at(sb)) {
                                    py1 = self.external.c.memory.get(resLevel.by1().at(sb));
                                }
                                if r == 0 {
                                    sbCoeffs = self.external.c.memory.get(tileComp.data());
                                } else if sb == 0 {
                                    sbCoeffs = self.external.c.memory.get(tileComp.data()).at(self.external.c.memory.get(resLevel.bx1().at(1))).at(-(self.external.c.memory.get(resLevel.bx0().at(1)) as i64));
                                } else if sb == 1 {
                                    sbCoeffs = self.external.c.memory.get(tileComp.data()).at(self.external.c.memory.get(resLevel.by1()).wrapping_sub(self.external.c.memory.get(resLevel.by0())).wrapping_mul(self.external.c.memory.get(tileComp.w())));
                                } else {
                                    sbCoeffs = self.external.c.memory.get(tileComp.data()).at(self.external.c.memory.get(resLevel.by1()).wrapping_sub(self.external.c.memory.get(resLevel.by0())).wrapping_mul(self.external.c.memory.get(tileComp.w()))).at(self.external.c.memory.get(resLevel.bx1().at(1)).wrapping_sub(self.external.c.memory.get(resLevel.bx0().at(1))));
                                }
                                cbCol0 = px0 >> self.external.c.memory.get(resLevel.codeBlockW());
                                cbCol1 = px1.wrapping_add((1_i32 << self.external.c.memory.get(resLevel.codeBlockW())) as u32).wrapping_sub(1) >> self.external.c.memory.get(resLevel.codeBlockW());
                                cbRow0 = py0 >> self.external.c.memory.get(resLevel.codeBlockH());
                                cbRow1 = py1.wrapping_add((1_i32 << self.external.c.memory.get(resLevel.codeBlockH())) as u32).wrapping_sub(1) >> self.external.c.memory.get(resLevel.codeBlockH());
                                self.external.c.memory.set(subband.nXCBs(), cbCol1.wrapping_sub(cbCol0));
                                self.external.c.memory.set(subband.nYCBs(), cbRow1.wrapping_sub(cbRow0));
                                n = self.external.c.memory.get(if self.external.c.memory.get(subband.nXCBs()) > self.external.c.memory.get(subband.nYCBs()) { subband.nXCBs() } else { subband.nYCBs() });
                                self.external.c.memory.set(subband.maxTTLevel(), 0);
                                n = n.wrapping_sub(1);
                                while n != 0 {
                                    self.external.c.memory.set(subband.maxTTLevel(), self.external.c.memory.get(subband.maxTTLevel()).wrapping_add(1));
                                    n >>= 1;
                                }
                                n = 0;
                                level = self.external.c.memory.get(subband.maxTTLevel()) as i32;
                                while level >= 0 {
                                    nx = self.external.c.memory.get(subband.nXCBs()).wrapping_add((1_i32 << level) as u32).wrapping_sub(1) >> level;
                                    ny = self.external.c.memory.get(subband.nYCBs()).wrapping_add((1_i32 << level) as u32).wrapping_sub(1) >> level;
                                    n = n.wrapping_add(nx.wrapping_mul(ny));
                                    level -= 1;
                                }
                                let value_56 = self.gmallocn(n as i32, 8).cast::<JPXTagTreeNode>();
                                self.external.c.memory.set(subband.inclusion(), value_56);
                                let value_57 = self.gmallocn(n as i32, 8).cast::<JPXTagTreeNode>();
                                self.external.c.memory.set(subband.zeroBitPlane(), value_57);
                                k = 0;
                                while k < n {
                                    self.external.c.memory.set(self.external.c.memory.get(subband.inclusion()).at(k).finished(), 0);
                                    self.external.c.memory.set(self.external.c.memory.get(subband.inclusion()).at(k).val(), 0);
                                    self.external.c.memory.set(self.external.c.memory.get(subband.zeroBitPlane()).at(k).finished(), 0);
                                    self.external.c.memory.set(self.external.c.memory.get(subband.zeroBitPlane()).at(k).val(), 0);
                                    k = k.wrapping_add(1);
                                }
                                let value_58 = self.gmallocn(self.external.c.memory.get(subband.nXCBs()).wrapping_mul(self.external.c.memory.get(subband.nYCBs())) as i32, 96).cast::<JPXCodeBlock>();
                                self.external.c.memory.set(subband.cbs(), value_58);
                                k = 0;
                                while k < self.external.c.memory.get(subband.nXCBs()).wrapping_mul(self.external.c.memory.get(subband.nYCBs())) {
                                    self.external.c.memory.set(self.external.c.memory.get(subband.cbs()).at(k).dataLen(), Ptr::null());
                                    self.external.c.memory.set(self.external.c.memory.get(subband.cbs()).at(k).touched(), Ptr::null());
                                    self.external.c.memory.set(self.external.c.memory.get(subband.cbs()).at(k).arithDecoder(), Ptr::null());
                                    self.external.c.memory.set(self.external.c.memory.get(subband.cbs()).at(k).stats(), Ptr::null());
                                    k = k.wrapping_add(1);
                                }
                                cb = self.external.c.memory.get(subband.cbs());
                                cbY = cbRow0;
                                while cbY < cbRow1 {
                                    cbX = cbCol0;
                                    while cbX < cbCol1 {
                                        self.external.c.memory.set(cb.x0(), cbX << self.external.c.memory.get(resLevel.codeBlockW()));
                                        self.external.c.memory.set(cb.x1(), self.external.c.memory.get(cb.x0()).wrapping_add(self.external.c.memory.get(resLevel.cbW())));
                                        if self.external.c.memory.get(cb.x0()) < px0 {
                                            self.external.c.memory.set(cb.x0(), px0);
                                        }
                                        if self.external.c.memory.get(cb.x1()) > px1 {
                                            self.external.c.memory.set(cb.x1(), px1);
                                        }
                                        self.external.c.memory.set(cb.y0(), cbY << self.external.c.memory.get(resLevel.codeBlockH()));
                                        self.external.c.memory.set(cb.y1(), self.external.c.memory.get(cb.y0()).wrapping_add(self.external.c.memory.get(resLevel.cbH())));
                                        if self.external.c.memory.get(cb.y0()) < py0 {
                                            self.external.c.memory.set(cb.y0(), py0);
                                        }
                                        if self.external.c.memory.get(cb.y1()) > py1 {
                                            self.external.c.memory.set(cb.y1(), py1);
                                        }
                                        self.external.c.memory.set(cb.seen(), 0);
                                        self.external.c.memory.set(cb.lBlock(), 3);
                                        self.external.c.memory.set(cb.nextPass(), 2);
                                        self.external.c.memory.set(cb.nZeroBitPlanes(), 0);
                                        self.external.c.memory.set(cb.dataLenSize(), 1);
                                        let value_59 = self.gmalloc(4).cast::<u32>();
                                        self.external.c.memory.set(cb.dataLen(), value_59);
                                        if r <= self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(self.external.c.memory.get(this.reduction()) as u32) {
                                            self.external.c.memory.set(cb.coeffs(), sbCoeffs.at(self.external.c.memory.get(cb.y0()).wrapping_sub(self.external.c.memory.get(resLevel.by0().at(sb))).wrapping_mul(self.external.c.memory.get(tileComp.w()))).at(self.external.c.memory.get(cb.x0()).wrapping_sub(self.external.c.memory.get(resLevel.bx0().at(sb)))));
                                            let value_60 = self.gmalloc(1_i32 << self.external.c.memory.get(resLevel.codeBlockW()).wrapping_add(self.external.c.memory.get(resLevel.codeBlockH()))).cast::<i8>();
                                            self.external.c.memory.set(cb.touched(), value_60);
                                            self.external.c.memory.set(cb.len(), 0);
                                            cbj = 0;
                                            while cbj < self.external.c.memory.get(cb.y1()).wrapping_sub(self.external.c.memory.get(cb.y0())) {
                                                cbi = 0;
                                                while cbi < self.external.c.memory.get(cb.x1()).wrapping_sub(self.external.c.memory.get(cb.x0())) {
                                                    self.external.c.memory.set(self.external.c.memory.get(cb.coeffs()).at(cbj.wrapping_mul(self.external.c.memory.get(tileComp.w())).wrapping_add(cbi)), 0);
                                                    cbi = cbi.wrapping_add(1);
                                                }
                                                cbj = cbj.wrapping_add(1);
                                            }
                                            self.external.c.memory.memset(self.external.c.memory.get(cb.touched()).cast::<Void>(), 0, 1_u64 << self.external.c.memory.get(resLevel.codeBlockW()).wrapping_add(self.external.c.memory.get(resLevel.codeBlockH())));
                                        } else {
                                            self.external.c.memory.set(cb.coeffs(), Ptr::null());
                                            self.external.c.memory.set(cb.touched(), Ptr::null());
                                            self.external.c.memory.set(cb.len(), 0);
                                        }
                                        cb = cb.at(1);
                                        cbX = cbX.wrapping_add(1);
                                    }
                                    cbY = cbY.wrapping_add(1);
                                }
                                sb = sb.wrapping_add(1);
                            }
                            precinct = precinct.at(1);
                            preCol = preCol.wrapping_add(1);
                        }
                        preRow = preRow.wrapping_add(1);
                    }
                    r = r.wrapping_add(1);
                }
                self.external.c.memory.set(comp, self.external.c.memory.get(comp).wrapping_add(1));
            }
            self.external.c.memory.set(tile.init(), 1);
        }
        let result = self.JPXStream_readTilePartData(this, self.external.c.memory.get(tileIdx), self.external.c.memory.get(tilePartLen), tilePartToEOC);
        self.external.c.memory.leave(frame);
        result
    }

    fn JPXStream_inverseTransform(&mut self, this: Ptr<JPXStream>, tileComp: Ptr<JPXTileComp>) {
        let mut resLevel: Ptr<JPXResLevel> = Ptr::null();
        let mut precinct: Ptr<JPXPrecinct> = Ptr::null();
        let mut subband: Ptr<JPXSubband> = Ptr::null();
        let mut cb: Ptr<JPXCodeBlock> = Ptr::null();
        let mut coeff0: Ptr<i32> = Ptr::null();
        let mut coeff: Ptr<i32> = Ptr::null();
        let mut touched0: Ptr<i8> = Ptr::null();
        let mut touched: Ptr<i8> = Ptr::null();
        let mut qStyle: u32 = 0;
        let mut guard: u32 = 0;
        let mut eps: u32 = 0;
        let mut shift: u32 = 0;
        let mut shift2: i32 = 0;
        let mut mu: f64 = 0.0;
        let mut val: i32 = 0;
        let mut r: u32 = 0;
        let mut pre: u32 = 0;
        let mut cbX: u32 = 0;
        let mut cbY: u32 = 0;
        let mut x: u32 = 0;
        let mut y: u32 = 0;
        resLevel = self.external.c.memory.get(tileComp.resLevels());
        qStyle = self.external.c.memory.get(tileComp.quantStyle()) & 31;
        guard = self.external.c.memory.get(tileComp.quantStyle()) >> 5 & 7;
        if qStyle == 0 {
            eps = self.external.c.memory.get(self.external.c.memory.get(tileComp.quantSteps())) >> 3 & 31;
            shift = guard.wrapping_add(eps).wrapping_sub(1);
            mu = 0.0;
        } else {
            shift = guard.wrapping_sub(1).wrapping_add(self.external.c.memory.get(tileComp.prec()));
            mu = 2048_u32.wrapping_add(self.external.c.memory.get(self.external.c.memory.get(tileComp.quantSteps())) & 2047) as f64 / 2048.0;
        }
        if self.external.c.memory.get(tileComp.transform()) == 0 {
            shift = shift.wrapping_add(24_u32.wrapping_sub(self.external.c.memory.get(tileComp.prec())));
        }
        pre = 0;
        while pre < self.external.c.memory.get(resLevel.nPrecincts()) {
            precinct = self.external.c.memory.get(resLevel.precincts()).at(pre);
            subband = self.external.c.memory.get(precinct.subbands());
            cb = self.external.c.memory.get(subband.cbs());
            cbY = 0;
            while cbY < self.external.c.memory.get(subband.nYCBs()) {
                cbX = 0;
                while cbX < self.external.c.memory.get(subband.nXCBs()) {
                    y = self.external.c.memory.get(cb.y0());
                    coeff0 = self.external.c.memory.get(cb.coeffs());
                    touched0 = self.external.c.memory.get(cb.touched());
                    while y < self.external.c.memory.get(cb.y1()) {
                        x = self.external.c.memory.get(cb.x0());
                        coeff = coeff0;
                        touched = touched0;
                        while x < self.external.c.memory.get(cb.x1()) {
                            val = self.external.c.memory.get(coeff);
                            if val != 0 {
                                shift2 = shift.wrapping_sub(self.external.c.memory.get(cb.nZeroBitPlanes()).wrapping_add(self.external.c.memory.get(cb.len()) as u32).wrapping_add(self.external.c.memory.get(touched) as u32)) as i32;
                                if shift2 > 0 {
                                    if val < 0 {
                                        val = (val << shift2) - (1_i32 << shift2 - 1);
                                    } else {
                                        val = (val << shift2) + (1_i32 << shift2 - 1);
                                    }
                                } else {
                                    val >>= -shift2;
                                }
                                if qStyle == 0 {
                                    if self.external.c.memory.get(tileComp.transform()) == 0 {
                                        val &= -1_i32 << 24_u32.wrapping_sub(self.external.c.memory.get(tileComp.prec()));
                                    }
                                } else {
                                    val = (val as f64 * mu) as i32;
                                }
                            }
                            self.external.c.memory.set(coeff, val);
                            x = x.wrapping_add(1);
                            coeff = coeff.at(1);
                            touched = touched.at(1);
                        }
                        y = y.wrapping_add(1);
                        coeff0 = coeff0.at(self.external.c.memory.get(tileComp.w()));
                        touched0 = touched0.at(self.external.c.memory.get(resLevel.cbW()));
                    }
                    cb = cb.at(1);
                    cbX = cbX.wrapping_add(1);
                }
                cbY = cbY.wrapping_add(1);
            }
            pre = pre.wrapping_add(1);
        }
        r = 1;
        while r <= self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(self.external.c.memory.get(this.reduction()) as u32) {
            resLevel = self.external.c.memory.get(tileComp.resLevels()).at(r);
            self.JPXStream_inverseTransformLevel(this, tileComp, r, resLevel);
            r = r.wrapping_add(1);
        }
    }

    fn JPXStream_inverseMultiCompAndDC(&mut self, this: Ptr<JPXStream>, tile: Ptr<JPXTile>) -> i32 {
        let mut tileComp: Ptr<JPXTileComp> = Ptr::null();
        let mut coeff: i32 = 0;
        let mut d0: i32 = 0;
        let mut d1: i32 = 0;
        let mut d2: i32 = 0;
        let mut t: i32 = 0;
        let mut minVal: i32 = 0;
        let mut maxVal: i32 = 0;
        let mut zeroVal: i32 = 0;
        let mut dataPtr: Ptr<i32> = Ptr::null();
        let mut j: u32 = 0;
        let mut comp: u32 = 0;
        let mut x: u32 = 0;
        let mut y: u32 = 0;
        if self.external.c.memory.get(tile.multiComp()) == 1 {
            if self.external.c.memory.get(this.img().nComps()) < 3 || self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).hSep()) != self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(1).hSep()) || self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).vSep()) != self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(1).vSep()) || self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(1).hSep()) != self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(2).hSep()) || self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(1).vSep()) != self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(2).vSep()) {
                return 0;
            }
            if self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).transform()) == 0 {
                j = 0;
                y = 0;
                while y < self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).h()) {
                    x = 0;
                    while x < self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).w()) {
                        d0 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).data()).at(j));
                        d1 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(1).data()).at(j));
                        d2 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(2).data()).at(j));
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).data()).at(j), (d0 as f64 + 1.4019999999999999 * d2 as f64 + 0.5) as i32);
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(1).data()).at(j), (d0 as f64 - 0.34412999999999999 * d1 as f64 - 0.71414 * d2 as f64 + 0.5) as i32);
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(2).data()).at(j), (d0 as f64 + 1.772 * d1 as f64 + 0.5) as i32);
                        j = j.wrapping_add(1);
                        x = x.wrapping_add(1);
                    }
                    y = y.wrapping_add(1);
                }
            } else {
                j = 0;
                y = 0;
                while y < self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).h()) {
                    x = 0;
                    while x < self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).w()) {
                        d0 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).data()).at(j));
                        d1 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(1).data()).at(j));
                        d2 = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(2).data()).at(j));
                        t = d0 - (d2 + d1 >> 2);
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(1).data()).at(j), t);
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).data()).at(j), d2 + t);
                        self.external.c.memory.set(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(2).data()).at(j), d1 + t);
                        j = j.wrapping_add(1);
                        x = x.wrapping_add(1);
                    }
                    y = y.wrapping_add(1);
                }
            }
        }
        comp = 0;
        while comp < self.external.c.memory.get(this.img().nComps()) {
            tileComp = self.external.c.memory.get(tile.tileComps()).at(comp);
            if self.external.c.memory.get(tileComp.sgned()) != 0 {
                minVal = -(1_i32 << self.external.c.memory.get(tileComp.prec()).wrapping_sub(1));
                maxVal = (1_i32 << self.external.c.memory.get(tileComp.prec()).wrapping_sub(1)) - 1;
                dataPtr = self.external.c.memory.get(tileComp.data());
                y = 0;
                while y < self.external.c.memory.get(tileComp.h()) {
                    x = 0;
                    while x < self.external.c.memory.get(tileComp.w()) {
                        coeff = self.external.c.memory.get(dataPtr);
                        if self.external.c.memory.get(tileComp.transform()) == 0 {
                            coeff >>= 24_u32.wrapping_sub(self.external.c.memory.get(tileComp.prec()));
                        }
                        if coeff < minVal {
                            coeff = minVal;
                        } else if coeff > maxVal {
                            coeff = maxVal;
                        }
                        let old = dataPtr;
                        dataPtr = old.at(1);
                        self.external.c.memory.set(old, coeff);
                        x = x.wrapping_add(1);
                    }
                    y = y.wrapping_add(1);
                }
            } else {
                maxVal = (1_i32 << self.external.c.memory.get(tileComp.prec())) - 1;
                zeroVal = 1_i32 << self.external.c.memory.get(tileComp.prec()).wrapping_sub(1);
                dataPtr = self.external.c.memory.get(tileComp.data());
                y = 0;
                while y < self.external.c.memory.get(tileComp.h()) {
                    x = 0;
                    while x < self.external.c.memory.get(tileComp.w()) {
                        coeff = self.external.c.memory.get(dataPtr);
                        if self.external.c.memory.get(tileComp.transform()) == 0 {
                            coeff >>= 24_u32.wrapping_sub(self.external.c.memory.get(tileComp.prec()));
                        }
                        coeff += zeroVal;
                        if coeff < 0 {
                            coeff = 0;
                        } else if coeff > maxVal {
                            coeff = maxVal;
                        }
                        let old_2 = dataPtr;
                        dataPtr = old_2.at(1);
                        self.external.c.memory.set(old_2, coeff);
                        x = x.wrapping_add(1);
                    }
                    y = y.wrapping_add(1);
                }
            }
            comp = comp.wrapping_add(1);
        }
        1
    }

    fn JPXStream_readByte(&mut self, this: Ptr<JPXStream>, x: Ptr<i32>) -> i32 {
        let mut c0: i32 = 0;
        c0 = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
        if c0 == -1 {
            return 0;
        }
        self.external.c.memory.set(x, c0);
        if c0 & 128 != 0 {
            self.external.c.memory.set(x, self.external.c.memory.get(x) | -256);
        }
        1
    }

    fn JPXStream_readTilePartData(&mut self, this: Ptr<JPXStream>, tileIdx: u32, mut tilePartLen: u32, tilePartToEOC: i32) -> i32 {
        let frame = self.external.c.memory.enter();
        let bits = self.external.c.memory.local::<u32>(1);
        let mut tile: Ptr<JPXTile> = Ptr::null();
        let mut tileComp: Ptr<JPXTileComp> = Ptr::null();
        let mut resLevel: Ptr<JPXResLevel> = Ptr::null();
        let mut precinct: Ptr<JPXPrecinct> = Ptr::null();
        let mut subband: Ptr<JPXSubband> = Ptr::null();
        let mut cb: Ptr<JPXCodeBlock> = Ptr::null();
        let mut ttVal: u32 = 0;
        let mut cbX: u32 = 0;
        let mut cbY: u32 = 0;
        let mut nx: u32 = 0;
        let mut ny: u32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut n: u32 = 0;
        let mut sb: u32 = 0;
        let mut level: i32 = 0;
        tile = self.external.c.memory.get(this.img().tiles()).at(tileIdx);
        'err: {
            while true {
                if self.external.c.memory.get(tile.done()) != 0 {
                    self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), tilePartLen);
                    self.external.c.memory.leave(frame);
                    return 1;
                }
                if tilePartToEOC != 0 {

                } else if tilePartLen == 0 {
                    break;
                }
                tileComp = self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp()));
                resLevel = self.external.c.memory.get(tileComp.resLevels()).at(self.external.c.memory.get(tile.res()));
                precinct = self.external.c.memory.get(resLevel.precincts()).at(self.external.c.memory.get(tile.precinct()));
                'nextpacket: {
                    if self.external.c.memory.get(resLevel.empty()) != 0 {
                        break 'nextpacket;
                    }
                    self.JPXStream_startBitBuf(this, tilePartLen);
                    if self.external.c.memory.get(tileComp.style()) & 2 != 0 {
                        self.JPXStream_skipSOP(this);
                    }
                    if self.JPXStream_readBits(this, 1, bits) == 0 {
                        break 'err;
                    }
                    if self.external.c.memory.get(bits) == 0 {
                        sb = 0;
                        while sb < (if self.external.c.memory.get(tile.res()) == 0 { 1 } else { 3 }) as u32 {
                            subband = self.external.c.memory.get(precinct.subbands()).at(sb);
                            cbY = 0;
                            while cbY < self.external.c.memory.get(subband.nYCBs()) {
                                cbX = 0;
                                while cbX < self.external.c.memory.get(subband.nXCBs()) {
                                    cb = self.external.c.memory.get(subband.cbs()).at(cbY.wrapping_mul(self.external.c.memory.get(subband.nXCBs())).wrapping_add(cbX));
                                    self.external.c.memory.set(cb.included(), 0);
                                    cbX = cbX.wrapping_add(1);
                                }
                                cbY = cbY.wrapping_add(1);
                            }
                            sb = sb.wrapping_add(1);
                        }
                    } else {
                        sb = 0;
                        while sb < (if self.external.c.memory.get(tile.res()) == 0 { 1 } else { 3 }) as u32 {
                            subband = self.external.c.memory.get(precinct.subbands()).at(sb);
                            cbY = 0;
                            while cbY < self.external.c.memory.get(subband.nYCBs()) {
                                cbX = 0;
                                while cbX < self.external.c.memory.get(subband.nXCBs()) {
                                    'step: {
                                        cb = self.external.c.memory.get(subband.cbs()).at(cbY.wrapping_mul(self.external.c.memory.get(subband.nXCBs())).wrapping_add(cbX));
                                        if self.external.c.memory.get(cb.x0()) >= self.external.c.memory.get(cb.x1()) || self.external.c.memory.get(cb.y0()) >= self.external.c.memory.get(cb.y1()) {
                                            self.external.c.memory.set(cb.included(), 0);
                                            break 'step;
                                        }
                                        if self.external.c.memory.get(cb.seen()) != 0 {
                                            if self.JPXStream_readBits(this, 1, cb.included()) == 0 {
                                                break 'err;
                                            }
                                        } else {
                                            ttVal = 0;
                                            i = 0;
                                            level = self.external.c.memory.get(subband.maxTTLevel()) as i32;
                                            'repeat: while level >= 0 {
                                                nx = self.external.c.memory.get(subband.nXCBs()).wrapping_add((1_i32 << level) as u32).wrapping_sub(1) >> level;
                                                ny = self.external.c.memory.get(subband.nYCBs()).wrapping_add((1_i32 << level) as u32).wrapping_sub(1) >> level;
                                                j = i.wrapping_add((cbY >> level).wrapping_mul(nx)).wrapping_add(cbX >> level);
                                                if self.external.c.memory.get(self.external.c.memory.get(subband.inclusion()).at(j).finished()) == 0 && self.external.c.memory.get(self.external.c.memory.get(subband.inclusion()).at(j).val()) == 0 {
                                                    self.external.c.memory.set(self.external.c.memory.get(subband.inclusion()).at(j).val(), ttVal);
                                                } else {
                                                    ttVal = self.external.c.memory.get(self.external.c.memory.get(subband.inclusion()).at(j).val());
                                                }
                                                while self.external.c.memory.get(self.external.c.memory.get(subband.inclusion()).at(j).finished()) == 0 && ttVal <= self.external.c.memory.get(tile.layer()) {
                                                    if self.JPXStream_readBits(this, 1, bits) == 0 {
                                                        break 'err;
                                                    }
                                                    if self.external.c.memory.get(bits) == 1 {
                                                        self.external.c.memory.set(self.external.c.memory.get(subband.inclusion()).at(j).finished(), 1);
                                                    } else {
                                                        ttVal = ttVal.wrapping_add(1);
                                                    }
                                                }
                                                self.external.c.memory.set(self.external.c.memory.get(subband.inclusion()).at(j).val(), ttVal);
                                                if ttVal > self.external.c.memory.get(tile.layer()) {
                                                    break 'repeat;
                                                }
                                                i = i.wrapping_add(nx.wrapping_mul(ny));
                                                level -= 1;
                                            }
                                            self.external.c.memory.set(cb.included(), i32::from(level < 0) as u32);
                                        }
                                        if self.external.c.memory.get(cb.included()) != 0 {
                                            if self.external.c.memory.get(cb.seen()) == 0 {
                                                ttVal = 0;
                                                i = 0;
                                                level = self.external.c.memory.get(subband.maxTTLevel()) as i32;
                                                while level >= 0 {
                                                    nx = self.external.c.memory.get(subband.nXCBs()).wrapping_add((1_i32 << level) as u32).wrapping_sub(1) >> level;
                                                    ny = self.external.c.memory.get(subband.nYCBs()).wrapping_add((1_i32 << level) as u32).wrapping_sub(1) >> level;
                                                    j = i.wrapping_add((cbY >> level).wrapping_mul(nx)).wrapping_add(cbX >> level);
                                                    if self.external.c.memory.get(self.external.c.memory.get(subband.zeroBitPlane()).at(j).finished()) == 0 && self.external.c.memory.get(self.external.c.memory.get(subband.zeroBitPlane()).at(j).val()) == 0 {
                                                        self.external.c.memory.set(self.external.c.memory.get(subband.zeroBitPlane()).at(j).val(), ttVal);
                                                    } else {
                                                        ttVal = self.external.c.memory.get(self.external.c.memory.get(subband.zeroBitPlane()).at(j).val());
                                                    }
                                                    while self.external.c.memory.get(self.external.c.memory.get(subband.zeroBitPlane()).at(j).finished()) == 0 {
                                                        if self.JPXStream_readBits(this, 1, bits) == 0 {
                                                            break 'err;
                                                        }
                                                        if self.external.c.memory.get(bits) == 1 {
                                                            self.external.c.memory.set(self.external.c.memory.get(subband.zeroBitPlane()).at(j).finished(), 1);
                                                        } else {
                                                            ttVal = ttVal.wrapping_add(1);
                                                        }
                                                    }
                                                    self.external.c.memory.set(self.external.c.memory.get(subband.zeroBitPlane()).at(j).val(), ttVal);
                                                    i = i.wrapping_add(nx.wrapping_mul(ny));
                                                    level -= 1;
                                                }
                                                self.external.c.memory.set(cb.nZeroBitPlanes(), ttVal);
                                            }
                                            if self.JPXStream_readBits(this, 1, bits) == 0 {
                                                break 'err;
                                            }
                                            if self.external.c.memory.get(bits) == 0 {
                                                self.external.c.memory.set(cb.nCodingPasses(), 1);
                                            } else {
                                                if self.JPXStream_readBits(this, 1, bits) == 0 {
                                                    break 'err;
                                                }
                                                if self.external.c.memory.get(bits) == 0 {
                                                    self.external.c.memory.set(cb.nCodingPasses(), 2);
                                                } else {
                                                    if self.JPXStream_readBits(this, 2, bits) == 0 {
                                                        break 'err;
                                                    }
                                                    if self.external.c.memory.get(bits) < 3 {
                                                        self.external.c.memory.set(cb.nCodingPasses(), 3_u32.wrapping_add(self.external.c.memory.get(bits)));
                                                    } else {
                                                        if self.JPXStream_readBits(this, 5, bits) == 0 {
                                                            break 'err;
                                                        }
                                                        if self.external.c.memory.get(bits) < 31 {
                                                            self.external.c.memory.set(cb.nCodingPasses(), 6_u32.wrapping_add(self.external.c.memory.get(bits)));
                                                        } else {
                                                            if self.JPXStream_readBits(this, 7, bits) == 0 {
                                                                break 'err;
                                                            }
                                                            self.external.c.memory.set(cb.nCodingPasses(), 37_u32.wrapping_add(self.external.c.memory.get(bits)));
                                                        }
                                                    }
                                                }
                                            }
                                            while true {
                                                if self.JPXStream_readBits(this, 1, bits) == 0 {
                                                    break 'err;
                                                }
                                                if self.external.c.memory.get(bits) == 0 {
                                                    break;
                                                }
                                                self.external.c.memory.set(cb.lBlock(), self.external.c.memory.get(cb.lBlock()).wrapping_add(1));
                                            }
                                            if self.external.c.memory.get(tileComp.codeBlockStyle()) & 4 != 0 {
                                                if self.external.c.memory.get(cb.nCodingPasses()) > self.external.c.memory.get(cb.dataLenSize()) {
                                                    self.external.c.memory.set(cb.dataLenSize(), self.external.c.memory.get(cb.nCodingPasses()));
                                                    let value = self.greallocn(self.external.c.memory.get(cb.dataLen()).cast::<Void>(), self.external.c.memory.get(cb.dataLenSize()) as i32, 4).cast::<u32>();
                                                    self.external.c.memory.set(cb.dataLen(), value);
                                                }
                                                i = 0;
                                                while i < self.external.c.memory.get(cb.nCodingPasses()) {
                                                    if self.JPXStream_readBits(this, self.external.c.memory.get(cb.lBlock()) as i32, self.external.c.memory.get(cb.dataLen()).at(i)) == 0 {
                                                        break 'err;
                                                    }
                                                    i = i.wrapping_add(1);
                                                }
                                            } else {
                                                n = self.external.c.memory.get(cb.lBlock());
                                                i = self.external.c.memory.get(cb.nCodingPasses()) >> 1;
                                                while i != 0 {
                                                    n = n.wrapping_add(1);
                                                    i >>= 1;
                                                }
                                                if self.JPXStream_readBits(this, n as i32, self.external.c.memory.get(cb.dataLen())) == 0 {
                                                    break 'err;
                                                }
                                            }
                                        }
                                    }
                                    cbX = cbX.wrapping_add(1);
                                }
                                cbY = cbY.wrapping_add(1);
                            }
                            sb = sb.wrapping_add(1);
                        }
                    }
                    if self.external.c.memory.get(tileComp.style()) & 4 != 0 {
                        self.JPXStream_skipEPH(this);
                    }
                    tilePartLen = self.JPXStream_finishBitBuf(this);
                    sb = 0;
                    while sb < (if self.external.c.memory.get(tile.res()) == 0 { 1 } else { 3 }) as u32 {
                        subband = self.external.c.memory.get(precinct.subbands()).at(sb);
                        cbY = 0;
                        while cbY < self.external.c.memory.get(subband.nYCBs()) {
                            cbX = 0;
                            while cbX < self.external.c.memory.get(subband.nXCBs()) {
                                cb = self.external.c.memory.get(subband.cbs()).at(cbY.wrapping_mul(self.external.c.memory.get(subband.nXCBs())).wrapping_add(cbX));
                                if self.external.c.memory.get(cb.included()) != 0 {
                                    if self.JPXStream_readCodeBlockData(this, tileComp, resLevel, precinct, subband, self.external.c.memory.get(tile.res()), sb, cb) == 0 {
                                        self.external.c.memory.leave(frame);
                                        return 0;
                                    }
                                    if self.external.c.memory.get(tileComp.codeBlockStyle()) & 4 != 0 {
                                        i = 0;
                                        while i < self.external.c.memory.get(cb.nCodingPasses()) {
                                            tilePartLen = tilePartLen.wrapping_sub(self.external.c.memory.get(self.external.c.memory.get(cb.dataLen()).at(i)));
                                            i = i.wrapping_add(1);
                                        }
                                    } else {
                                        tilePartLen = tilePartLen.wrapping_sub(self.external.c.memory.get(self.external.c.memory.get(cb.dataLen())));
                                    }
                                    self.external.c.memory.set(cb.seen(), 1);
                                }
                                cbX = cbX.wrapping_add(1);
                            }
                            cbY = cbY.wrapping_add(1);
                        }
                        sb = sb.wrapping_add(1);
                    }
                }
                match self.external.c.memory.get(tile.progOrder()) {
                    0 => {
                        loop {
                            self.external.c.memory.set(tile.precinct(), self.external.c.memory.get(tile.precinct()).wrapping_add(1));
                            if self.external.c.memory.get(tile.precinct()) == self.external.c.memory.get(tile.maxNPrecincts()) {
                                self.external.c.memory.set(tile.precinct(), 0);
                                self.external.c.memory.set(tile.comp(), self.external.c.memory.get(tile.comp()).wrapping_add(1));
                                if self.external.c.memory.get(tile.comp()) == self.external.c.memory.get(this.img().nComps()) {
                                    self.external.c.memory.set(tile.comp(), 0);
                                    self.external.c.memory.set(tile.res(), self.external.c.memory.get(tile.res()).wrapping_add(1));
                                    if self.external.c.memory.get(tile.res()) == self.external.c.memory.get(tile.maxNDecompLevels()).wrapping_add(1) {
                                        self.external.c.memory.set(tile.res(), 0);
                                        self.external.c.memory.set(tile.layer(), self.external.c.memory.get(tile.layer()).wrapping_add(1));
                                        if self.external.c.memory.get(tile.layer()) == self.external.c.memory.get(tile.nLayers()) {
                                            self.external.c.memory.set(tile.layer(), 0);
                                            self.external.c.memory.set(tile.done(), 1);
                                        }
                                    }
                                }
                            }
                            if !(self.external.c.memory.get(tile.done()) == 0 && (self.external.c.memory.get(tile.res()) > self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).nDecompLevels()) || self.external.c.memory.get(tile.precinct()) >= self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).resLevels()).at(self.external.c.memory.get(tile.res())).nPrecincts()))) {
                                break;
                            }
                        }
                    }
                    1 => {
                        loop {
                            self.external.c.memory.set(tile.precinct(), self.external.c.memory.get(tile.precinct()).wrapping_add(1));
                            if self.external.c.memory.get(tile.precinct()) == self.external.c.memory.get(tile.maxNPrecincts()) {
                                self.external.c.memory.set(tile.precinct(), 0);
                                self.external.c.memory.set(tile.comp(), self.external.c.memory.get(tile.comp()).wrapping_add(1));
                                if self.external.c.memory.get(tile.comp()) == self.external.c.memory.get(this.img().nComps()) {
                                    self.external.c.memory.set(tile.comp(), 0);
                                    self.external.c.memory.set(tile.layer(), self.external.c.memory.get(tile.layer()).wrapping_add(1));
                                    if self.external.c.memory.get(tile.layer()) == self.external.c.memory.get(tile.nLayers()) {
                                        self.external.c.memory.set(tile.layer(), 0);
                                        self.external.c.memory.set(tile.res(), self.external.c.memory.get(tile.res()).wrapping_add(1));
                                        if self.external.c.memory.get(tile.res()) == self.external.c.memory.get(tile.maxNDecompLevels()).wrapping_add(1) {
                                            self.external.c.memory.set(tile.res(), 0);
                                            self.external.c.memory.set(tile.done(), 1);
                                        }
                                    }
                                }
                            }
                            if !(self.external.c.memory.get(tile.done()) == 0 && (self.external.c.memory.get(tile.res()) > self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).nDecompLevels()) || self.external.c.memory.get(tile.precinct()) >= self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).resLevels()).at(self.external.c.memory.get(tile.res())).nPrecincts()))) {
                                break;
                            }
                        }
                    }
                    2 => {
                        loop {
                            self.external.c.memory.set(tile.layer(), self.external.c.memory.get(tile.layer()).wrapping_add(1));
                            if self.external.c.memory.get(tile.layer()) == self.external.c.memory.get(tile.nLayers()) {
                                self.external.c.memory.set(tile.layer(), 0);
                                self.external.c.memory.set(tile.comp(), self.external.c.memory.get(tile.comp()).wrapping_add(1));
                                if self.external.c.memory.get(tile.comp()) == self.external.c.memory.get(this.img().nComps()) {
                                    self.external.c.memory.set(tile.comp(), 0);
                                    self.external.c.memory.set(tile.precinct(), self.external.c.memory.get(tile.precinct()).wrapping_add(1));
                                    if self.external.c.memory.get(tile.precinct()) == self.external.c.memory.get(tile.maxNPrecincts()) {
                                        self.external.c.memory.set(tile.precinct(), 0);
                                        self.external.c.memory.set(tile.res(), self.external.c.memory.get(tile.res()).wrapping_add(1));
                                        if self.external.c.memory.get(tile.res()) == self.external.c.memory.get(tile.maxNDecompLevels()).wrapping_add(1) {
                                            self.external.c.memory.set(tile.res(), 0);
                                            self.external.c.memory.set(tile.done(), 1);
                                        }
                                    }
                                }
                            }
                            if !(self.external.c.memory.get(tile.done()) == 0 && (self.external.c.memory.get(tile.res()) > self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).nDecompLevels()) || self.external.c.memory.get(tile.precinct()) >= self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).resLevels()).at(self.external.c.memory.get(tile.res())).nPrecincts()))) {
                                break;
                            }
                        }
                    }
                    3 => {
                        loop {
                            self.external.c.memory.set(tile.layer(), self.external.c.memory.get(tile.layer()).wrapping_add(1));
                            if self.external.c.memory.get(tile.layer()) == self.external.c.memory.get(tile.nLayers()) {
                                self.external.c.memory.set(tile.layer(), 0);
                                self.external.c.memory.set(tile.res(), self.external.c.memory.get(tile.res()).wrapping_add(1));
                                if self.external.c.memory.get(tile.res()) == self.external.c.memory.get(tile.maxNDecompLevels()).wrapping_add(1) {
                                    self.external.c.memory.set(tile.res(), 0);
                                    self.external.c.memory.set(tile.comp(), self.external.c.memory.get(tile.comp()).wrapping_add(1));
                                    if self.external.c.memory.get(tile.comp()) == self.external.c.memory.get(this.img().nComps()) {
                                        self.external.c.memory.set(tile.comp(), 0);
                                        self.external.c.memory.set(tile.precinct(), self.external.c.memory.get(tile.precinct()).wrapping_add(1));
                                        if self.external.c.memory.get(tile.precinct()) == self.external.c.memory.get(tile.maxNPrecincts()) {
                                            self.external.c.memory.set(tile.precinct(), 0);
                                            self.external.c.memory.set(tile.done(), 1);
                                        }
                                    }
                                }
                            }
                            if !(self.external.c.memory.get(tile.done()) == 0 && (self.external.c.memory.get(tile.res()) > self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).nDecompLevels()) || self.external.c.memory.get(tile.precinct()) >= self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).resLevels()).at(self.external.c.memory.get(tile.res())).nPrecincts()))) {
                                break;
                            }
                        }
                    }
                    4 => {
                        loop {
                            self.external.c.memory.set(tile.layer(), self.external.c.memory.get(tile.layer()).wrapping_add(1));
                            if self.external.c.memory.get(tile.layer()) == self.external.c.memory.get(tile.nLayers()) {
                                self.external.c.memory.set(tile.layer(), 0);
                                self.external.c.memory.set(tile.res(), self.external.c.memory.get(tile.res()).wrapping_add(1));
                                if self.external.c.memory.get(tile.res()) == self.external.c.memory.get(tile.maxNDecompLevels()).wrapping_add(1) {
                                    self.external.c.memory.set(tile.res(), 0);
                                    self.external.c.memory.set(tile.precinct(), self.external.c.memory.get(tile.precinct()).wrapping_add(1));
                                    if self.external.c.memory.get(tile.precinct()) == self.external.c.memory.get(tile.maxNPrecincts()) {
                                        self.external.c.memory.set(tile.precinct(), 0);
                                        self.external.c.memory.set(tile.comp(), self.external.c.memory.get(tile.comp()).wrapping_add(1));
                                        if self.external.c.memory.get(tile.comp()) == self.external.c.memory.get(this.img().nComps()) {
                                            self.external.c.memory.set(tile.comp(), 0);
                                            self.external.c.memory.set(tile.done(), 1);
                                        }
                                    }
                                }
                            }
                            if !(self.external.c.memory.get(tile.done()) == 0 && (self.external.c.memory.get(tile.res()) > self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).nDecompLevels()) || self.external.c.memory.get(tile.precinct()) >= self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(tile.tileComps()).at(self.external.c.memory.get(tile.comp())).resLevels()).at(self.external.c.memory.get(tile.res())).nPrecincts()))) {
                                break;
                            }
                        }
                    }
                    _ => {}
                }
            }
            self.external.c.memory.leave(frame);
            return 1;
        }
        let value_2 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
        self.c_error(1, value_2, c!(b"Error in JPX stream"), &[]);
        self.external.c.memory.leave(frame);
        0
    }

    fn JPXStream_inverseTransformLevel(&mut self, this: Ptr<JPXStream>, tileComp: Ptr<JPXTileComp>, r: u32, resLevel: Ptr<JPXResLevel>) {
        let mut precinct: Ptr<JPXPrecinct> = Ptr::null();
        let mut subband: Ptr<JPXSubband> = Ptr::null();
        let mut cb: Ptr<JPXCodeBlock> = Ptr::null();
        let mut coeff0: Ptr<i32> = Ptr::null();
        let mut coeff: Ptr<i32> = Ptr::null();
        let mut touched0: Ptr<i8> = Ptr::null();
        let mut touched: Ptr<i8> = Ptr::null();
        let mut qStyle: u32 = 0;
        let mut guard: u32 = 0;
        let mut eps: u32 = 0;
        let mut shift: u32 = 0;
        let mut t: u32 = 0;
        let mut shift2: i32 = 0;
        let mut mu: f64 = 0.0;
        let mut val: i32 = 0;
        let mut dataPtr: Ptr<i32> = Ptr::null();
        let mut bufPtr: Ptr<i32> = Ptr::null();
        let mut nx1: u32 = 0;
        let mut nx2: u32 = 0;
        let mut ny1: u32 = 0;
        let mut ny2: u32 = 0;
        let mut offset: u32 = 0;
        let mut x: u32 = 0;
        let mut y: u32 = 0;
        let mut sb: u32 = 0;
        let mut pre: u32 = 0;
        let mut cbX: u32 = 0;
        let mut cbY: u32 = 0;
        qStyle = self.external.c.memory.get(tileComp.quantStyle()) & 31;
        guard = self.external.c.memory.get(tileComp.quantStyle()) >> 5 & 7;
        nx1 = self.external.c.memory.get(resLevel.bx1().at(1)).wrapping_sub(self.external.c.memory.get(resLevel.bx0().at(1)));
        nx2 = nx1.wrapping_add(self.external.c.memory.get(resLevel.bx1())).wrapping_sub(self.external.c.memory.get(resLevel.bx0()));
        ny1 = self.external.c.memory.get(resLevel.by1()).wrapping_sub(self.external.c.memory.get(resLevel.by0()));
        ny2 = ny1.wrapping_add(self.external.c.memory.get(resLevel.by1().at(1))).wrapping_sub(self.external.c.memory.get(resLevel.by0().at(1)));
        if nx2 == 0 || ny2 == 0 {
            return;
        }
        sb = 0;
        while sb < 3 {
            if qStyle == 0 {
                eps = self.external.c.memory.get(self.external.c.memory.get(tileComp.quantSteps()).at(3_u32.wrapping_mul(r).wrapping_sub(2).wrapping_add(sb))) >> 3 & 31;
                shift = guard.wrapping_add(eps).wrapping_sub(1);
                mu = 0.0;
            } else {
                shift = guard.wrapping_add(self.external.c.memory.get(tileComp.prec()));
                if sb == 2 {
                    shift = shift.wrapping_add(1);
                }
                t = self.external.c.memory.get(self.external.c.memory.get(tileComp.quantSteps()).at(if qStyle == 1 { 0 } else { 3_u32.wrapping_mul(r).wrapping_sub(2).wrapping_add(sb) }));
                mu = 2048_u32.wrapping_add(t & 2047) as f64 / 2048.0;
            }
            if self.external.c.memory.get(tileComp.transform()) == 0 {
                shift = shift.wrapping_add(24_u32.wrapping_sub(self.external.c.memory.get(tileComp.prec())));
            }
            pre = 0;
            while pre < self.external.c.memory.get(resLevel.nPrecincts()) {
                precinct = self.external.c.memory.get(resLevel.precincts()).at(pre);
                subband = self.external.c.memory.get(precinct.subbands()).at(sb);
                cb = self.external.c.memory.get(subband.cbs());
                cbY = 0;
                while cbY < self.external.c.memory.get(subband.nYCBs()) {
                    cbX = 0;
                    while cbX < self.external.c.memory.get(subband.nXCBs()) {
                        y = self.external.c.memory.get(cb.y0());
                        coeff0 = self.external.c.memory.get(cb.coeffs());
                        touched0 = self.external.c.memory.get(cb.touched());
                        while y < self.external.c.memory.get(cb.y1()) {
                            x = self.external.c.memory.get(cb.x0());
                            coeff = coeff0;
                            touched = touched0;
                            while x < self.external.c.memory.get(cb.x1()) {
                                val = self.external.c.memory.get(coeff);
                                if val != 0 {
                                    shift2 = shift.wrapping_sub(self.external.c.memory.get(cb.nZeroBitPlanes()).wrapping_add(self.external.c.memory.get(cb.len()) as u32).wrapping_add(self.external.c.memory.get(touched) as u32)) as i32;
                                    if shift2 > 0 {
                                        if val < 0 {
                                            val = (val << shift2) - (1_i32 << shift2 - 1);
                                        } else {
                                            val = (val << shift2) + (1_i32 << shift2 - 1);
                                        }
                                    } else {
                                        val >>= -shift2;
                                    }
                                    if qStyle == 0 {
                                        if self.external.c.memory.get(tileComp.transform()) == 0 {
                                            val &= -1_i32 << 24_u32.wrapping_sub(self.external.c.memory.get(tileComp.prec()));
                                        }
                                    } else {
                                        val = (val as f64 * mu) as i32;
                                    }
                                }
                                self.external.c.memory.set(coeff, val);
                                x = x.wrapping_add(1);
                                coeff = coeff.at(1);
                                touched = touched.at(1);
                            }
                            y = y.wrapping_add(1);
                            coeff0 = coeff0.at(self.external.c.memory.get(tileComp.w()));
                            touched0 = touched0.at(self.external.c.memory.get(resLevel.cbW()));
                        }
                        cb = cb.at(1);
                        cbX = cbX.wrapping_add(1);
                    }
                    cbY = cbY.wrapping_add(1);
                }
                pre = pre.wrapping_add(1);
            }
            sb = sb.wrapping_add(1);
        }
        offset = 3_u32.wrapping_add(self.external.c.memory.get(resLevel.x0()) & 1);
        y = 0;
        dataPtr = self.external.c.memory.get(tileComp.data());
        while y < ny2 {
            if self.external.c.memory.get(resLevel.bx0()) == self.external.c.memory.get(resLevel.bx0().at(1)) {
                x = 0;
                bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset);
                while x < nx1 {
                    self.external.c.memory.set(bufPtr, self.external.c.memory.get(dataPtr.at(x)));
                    x = x.wrapping_add(1);
                    bufPtr = bufPtr.at(2);
                }
                x = nx1;
                bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset).at(1);
                while x < nx2 {
                    self.external.c.memory.set(bufPtr, self.external.c.memory.get(dataPtr.at(x)));
                    x = x.wrapping_add(1);
                    bufPtr = bufPtr.at(2);
                }
            } else {
                x = 0;
                bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset).at(1);
                while x < nx1 {
                    self.external.c.memory.set(bufPtr, self.external.c.memory.get(dataPtr.at(x)));
                    x = x.wrapping_add(1);
                    bufPtr = bufPtr.at(2);
                }
                x = nx1;
                bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset);
                while x < nx2 {
                    self.external.c.memory.set(bufPtr, self.external.c.memory.get(dataPtr.at(x)));
                    x = x.wrapping_add(1);
                    bufPtr = bufPtr.at(2);
                }
            }
            self.JPXStream_inverseTransform1D(this, tileComp, self.external.c.memory.get(tileComp.buf()), offset, nx2);
            x = 0;
            bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset);
            while x < nx2 {
                self.external.c.memory.set(dataPtr.at(x), self.external.c.memory.get(bufPtr));
                x = x.wrapping_add(1);
                bufPtr = bufPtr.at(1);
            }
            y = y.wrapping_add(1);
            dataPtr = dataPtr.at(self.external.c.memory.get(tileComp.w()));
        }
        offset = 3_u32.wrapping_add(self.external.c.memory.get(resLevel.y0()) & 1);
        x = 0;
        dataPtr = self.external.c.memory.get(tileComp.data());
        while x < nx2 {
            if self.external.c.memory.get(resLevel.by0()) == self.external.c.memory.get(resLevel.by0().at(1)) {
                y = 0;
                bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset);
                while y < ny1 {
                    self.external.c.memory.set(bufPtr, self.external.c.memory.get(dataPtr.at(y.wrapping_mul(self.external.c.memory.get(tileComp.w())))));
                    y = y.wrapping_add(1);
                    bufPtr = bufPtr.at(2);
                }
                y = ny1;
                bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset).at(1);
                while y < ny2 {
                    self.external.c.memory.set(bufPtr, self.external.c.memory.get(dataPtr.at(y.wrapping_mul(self.external.c.memory.get(tileComp.w())))));
                    y = y.wrapping_add(1);
                    bufPtr = bufPtr.at(2);
                }
            } else {
                y = 0;
                bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset).at(1);
                while y < ny1 {
                    self.external.c.memory.set(bufPtr, self.external.c.memory.get(dataPtr.at(y.wrapping_mul(self.external.c.memory.get(tileComp.w())))));
                    y = y.wrapping_add(1);
                    bufPtr = bufPtr.at(2);
                }
                y = ny1;
                bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset);
                while y < ny2 {
                    self.external.c.memory.set(bufPtr, self.external.c.memory.get(dataPtr.at(y.wrapping_mul(self.external.c.memory.get(tileComp.w())))));
                    y = y.wrapping_add(1);
                    bufPtr = bufPtr.at(2);
                }
            }
            self.JPXStream_inverseTransform1D(this, tileComp, self.external.c.memory.get(tileComp.buf()), offset, ny2);
            y = 0;
            bufPtr = self.external.c.memory.get(tileComp.buf()).at(offset);
            while y < ny2 {
                self.external.c.memory.set(dataPtr.at(y.wrapping_mul(self.external.c.memory.get(tileComp.w()))), self.external.c.memory.get(bufPtr));
                y = y.wrapping_add(1);
                bufPtr = bufPtr.at(1);
            }
            x = x.wrapping_add(1);
            dataPtr = dataPtr.at(1);
        }
    }

    fn JPXStream_startBitBuf(&mut self, this: Ptr<JPXStream>, byteCountA: u32) {
        self.external.c.memory.set(this.bitBufLen(), 0);
        self.external.c.memory.set(this.bitBufSkip(), 0);
        self.external.c.memory.set(this.byteCount(), byteCountA);
    }

    fn JPXStream_skipSOP(&mut self, this: Ptr<JPXStream>) {
        if self.external.c.memory.get(this.byteCount()) >= 6 && self.BufStream_lookChar_2(self.external.c.memory.get(this.bufStr()), 0) == 255 && self.BufStream_lookChar_2(self.external.c.memory.get(this.bufStr()), 1) == 145 {
            self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), 6);
            self.external.c.memory.set(this.byteCount(), self.external.c.memory.get(this.byteCount()).wrapping_sub(6));
            self.external.c.memory.set(this.bitBufLen(), 0);
            self.external.c.memory.set(this.bitBufSkip(), 0);
        }
    }

    fn JPXStream_readBits(&mut self, this: Ptr<JPXStream>, nBits: i32, x: Ptr<u32>) -> i32 {
        let mut c: i32 = 0;
        while self.external.c.memory.get(this.bitBufLen()) < nBits {
            if self.external.c.memory.get(this.byteCount()) == 0 || {
                c = self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
                c == -1
            } {
                return 0;
            }
            self.external.c.memory.set(this.byteCount(), self.external.c.memory.get(this.byteCount()).wrapping_sub(1));
            if self.external.c.memory.get(this.bitBufSkip()) != 0 {
                self.external.c.memory.set(this.bitBuf(), self.external.c.memory.get(this.bitBuf()) << 7 | (c & 127) as u32);
                self.external.c.memory.set(this.bitBufLen(), self.external.c.memory.get(this.bitBufLen()) + 7);
            } else {
                self.external.c.memory.set(this.bitBuf(), self.external.c.memory.get(this.bitBuf()) << 8 | (c & 255) as u32);
                self.external.c.memory.set(this.bitBufLen(), self.external.c.memory.get(this.bitBufLen()) + 8);
            }
            self.external.c.memory.set(this.bitBufSkip(), i32::from(c == 255));
        }
        self.external.c.memory.set(x, self.external.c.memory.get(this.bitBuf()) >> self.external.c.memory.get(this.bitBufLen()) - nBits & ((1_i32 << nBits) - 1) as u32);
        self.external.c.memory.set(this.bitBufLen(), self.external.c.memory.get(this.bitBufLen()) - nBits);
        1
    }

    fn JPXStream_skipEPH(&mut self, this: Ptr<JPXStream>) {
        let mut k: i32 = 0;
        k = if self.external.c.memory.get(this.bitBufSkip()) != 0 { 1 } else { 0 };
        if self.external.c.memory.get(this.byteCount()) >= (k + 2) as u32 && self.BufStream_lookChar_2(self.external.c.memory.get(this.bufStr()), k) == 255 && self.BufStream_lookChar_2(self.external.c.memory.get(this.bufStr()), k + 1) == 146 {
            self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), (k + 2) as u32);
            self.external.c.memory.set(this.byteCount(), self.external.c.memory.get(this.byteCount()).wrapping_sub((k + 2) as u32));
            self.external.c.memory.set(this.bitBufLen(), 0);
            self.external.c.memory.set(this.bitBufSkip(), 0);
        }
    }

    fn JPXStream_finishBitBuf(&mut self, this: Ptr<JPXStream>) -> u32 {
        if self.external.c.memory.get(this.bitBufSkip()) != 0 {
            self.Stream_getChar_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>());
            self.external.c.memory.set(this.byteCount(), self.external.c.memory.get(this.byteCount()).wrapping_sub(1));
        }
        self.external.c.memory.get(this.byteCount())
    }

    fn JPXStream_readCodeBlockData(&mut self, this: Ptr<JPXStream>, tileComp: Ptr<JPXTileComp>, resLevel: Ptr<JPXResLevel>, precinct: Ptr<JPXPrecinct>, subband: Ptr<JPXSubband>, res: u32, sb: u32, cb: Ptr<JPXCodeBlock>) -> i32 {
        let mut coeff0: Ptr<i32> = Ptr::null();
        let mut coeff1: Ptr<i32> = Ptr::null();
        let mut coeff: Ptr<i32> = Ptr::null();
        let mut touched0: Ptr<i8> = Ptr::null();
        let mut touched1: Ptr<i8> = Ptr::null();
        let mut touched: Ptr<i8> = Ptr::null();
        let mut horiz: u32 = 0;
        let mut vert: u32 = 0;
        let mut diag: u32 = 0;
        let mut all: u32 = 0;
        let mut cx: u32 = 0;
        let mut xorBit: u32 = 0;
        let mut horizSign: i32 = 0;
        let mut vertSign: i32 = 0;
        let mut bit: i32 = 0;
        let mut segSym: i32 = 0;
        let mut n: u32 = 0;
        let mut i: u32 = 0;
        let mut x: u32 = 0;
        let mut y0: u32 = 0;
        let mut y1: u32 = 0;
        if res > self.external.c.memory.get(tileComp.nDecompLevels()).wrapping_sub(self.external.c.memory.get(this.reduction()) as u32) {
            if self.external.c.memory.get(tileComp.codeBlockStyle()) & 4 != 0 {
                n = 0;
                i = 0;
                while i < self.external.c.memory.get(cb.nCodingPasses()) {
                    n = n.wrapping_add(self.external.c.memory.get(self.external.c.memory.get(cb.dataLen()).at(i)));
                    i = i.wrapping_add(1);
                }
            } else {
                n = self.external.c.memory.get(self.external.c.memory.get(cb.dataLen()));
            }
            self.Stream_discardChars_virtual(self.external.c.memory.get(this.bufStr()).cast::<Stream>(), n);
            return 1;
        }
        if !self.external.c.memory.get(cb.arithDecoder()).is_null() {
            self.JArithmeticDecoder_restart(self.external.c.memory.get(cb.arithDecoder()), self.external.c.memory.get(self.external.c.memory.get(cb.dataLen())) as i32);
        } else {
            let value = self.JArithmeticDecoder_new();
            self.external.c.memory.set(cb.arithDecoder(), value);
            self.JArithmeticDecoder_setStream_2(self.external.c.memory.get(cb.arithDecoder()), self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(self.external.c.memory.get(cb.dataLen())) as i32);
            self.JArithmeticDecoder_start(self.external.c.memory.get(cb.arithDecoder()));
            let value_2 = self.JArithmeticDecoderStats_new(19);
            self.external.c.memory.set(cb.stats(), value_2);
            self.JArithmeticDecoderStats_setEntry(self.external.c.memory.get(cb.stats()), 0, 4, 0);
            self.JArithmeticDecoderStats_setEntry(self.external.c.memory.get(cb.stats()), 17, 3, 0);
            self.JArithmeticDecoderStats_setEntry(self.external.c.memory.get(cb.stats()), 18, 46, 0);
        }
        i = 0;
        while i < self.external.c.memory.get(cb.nCodingPasses()) {
            if self.external.c.memory.get(tileComp.codeBlockStyle()) & 4 != 0 && i > 0 {
                self.JArithmeticDecoder_setStream_2(self.external.c.memory.get(cb.arithDecoder()), self.external.c.memory.get(this.bufStr()).cast::<Stream>(), self.external.c.memory.get(self.external.c.memory.get(cb.dataLen()).at(i)) as i32);
                self.JArithmeticDecoder_start(self.external.c.memory.get(cb.arithDecoder()));
            }
            match self.external.c.memory.get(cb.nextPass()) {
                0 => {
                    y0 = self.external.c.memory.get(cb.y0());
                    coeff0 = self.external.c.memory.get(cb.coeffs());
                    touched0 = self.external.c.memory.get(cb.touched());
                    while y0 < self.external.c.memory.get(cb.y1()) {
                        x = self.external.c.memory.get(cb.x0());
                        coeff1 = coeff0;
                        touched1 = touched0;
                        while x < self.external.c.memory.get(cb.x1()) {
                            y1 = 0;
                            coeff = coeff1;
                            touched = touched1;
                            while y1 < 4 && y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()) {
                                if self.external.c.memory.get(coeff) == 0 {
                                    diag = 0;
                                    vert = diag;
                                    horiz = vert;
                                    vertSign = 2;
                                    horizSign = vertSign;
                                    if x > self.external.c.memory.get(cb.x0()) {
                                        if self.external.c.memory.get(coeff.at(-1)) != 0 {
                                            horiz = horiz.wrapping_add(1);
                                            horizSign += if self.external.c.memory.get(coeff.at(-1)) < 0 { -1 } else { 1 };
                                        }
                                        if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                            diag = diag.wrapping_add((if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32) - 1)) != 0 { 1 } else { 0 }) as u32);
                                        }
                                        if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                            diag = diag.wrapping_add((if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()).wrapping_sub(1))) != 0 { 1 } else { 0 }) as u32);
                                        }
                                    }
                                    if x < self.external.c.memory.get(cb.x1()).wrapping_sub(1) {
                                        if self.external.c.memory.get(coeff.at(1)) != 0 {
                                            horiz = horiz.wrapping_add(1);
                                            horizSign += if self.external.c.memory.get(coeff.at(1)) < 0 { -1 } else { 1 };
                                        }
                                        if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                            diag = diag.wrapping_add((if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32) + 1)) != 0 { 1 } else { 0 }) as u32);
                                        }
                                        if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                            diag = diag.wrapping_add((if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()).wrapping_add(1))) != 0 { 1 } else { 0 }) as u32);
                                        }
                                    }
                                    if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                        if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32))) != 0 {
                                            vert = vert.wrapping_add(1);
                                            vertSign += if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32))) < 0 { -1 } else { 1 };
                                        }
                                    }
                                    if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                        if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()))) != 0 {
                                            vert = vert.wrapping_add(1);
                                            vertSign += if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()))) < 0 { -1 } else { 1 };
                                        }
                                    }
                                    cx = self.external.c.memory.get(self.external.c.sigPropContext.at(horiz).elements().at(vert).elements().at(diag).elements().at(if res == 0 { 1 } else { sb }));
                                    if cx != 0 {
                                        if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), cx, self.external.c.memory.get(cb.stats())) != 0 {
                                            cx = self.external.c.memory.get(self.external.c.signContext.at(horizSign).elements().at(vertSign).elements());
                                            xorBit = self.external.c.memory.get(self.external.c.signContext.at(horizSign).elements().at(vertSign).elements().at(1));
                                            if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), cx, self.external.c.memory.get(cb.stats())) as u32 ^ xorBit != 0 {
                                                self.external.c.memory.set(coeff, -1);
                                            } else {
                                                self.external.c.memory.set(coeff, 1);
                                            }
                                        }
                                        self.external.c.memory.set(touched, 1);
                                    }
                                }
                                y1 = y1.wrapping_add(1);
                                coeff = coeff.at(self.external.c.memory.get(tileComp.w()));
                                touched = touched.at(self.external.c.memory.get(resLevel.cbW()));
                            }
                            x = x.wrapping_add(1);
                            coeff1 = coeff1.at(1);
                            touched1 = touched1.at(1);
                        }
                        y0 = y0.wrapping_add(4);
                        coeff0 = coeff0.at(4_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())));
                        touched0 = touched0.at(4_i32 << self.external.c.memory.get(resLevel.codeBlockW()));
                    }
                    self.external.c.memory.set(cb.nextPass(), self.external.c.memory.get(cb.nextPass()).wrapping_add(1));
                }
                1 => {
                    y0 = self.external.c.memory.get(cb.y0());
                    coeff0 = self.external.c.memory.get(cb.coeffs());
                    touched0 = self.external.c.memory.get(cb.touched());
                    while y0 < self.external.c.memory.get(cb.y1()) {
                        x = self.external.c.memory.get(cb.x0());
                        coeff1 = coeff0;
                        touched1 = touched0;
                        while x < self.external.c.memory.get(cb.x1()) {
                            y1 = 0;
                            coeff = coeff1;
                            touched = touched1;
                            while y1 < 4 && y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()) {
                                if self.external.c.memory.get(coeff) != 0 && self.external.c.memory.get(touched) == 0 {
                                    if self.external.c.memory.get(coeff) == 1 || self.external.c.memory.get(coeff) == -1 {
                                        all = 0;
                                        if x > self.external.c.memory.get(cb.x0()) {
                                            all = all.wrapping_add((if self.external.c.memory.get(coeff.at(-1)) != 0 { 1 } else { 0 }) as u32);
                                            if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                                all = all.wrapping_add((if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32) - 1)) != 0 { 1 } else { 0 }) as u32);
                                            }
                                            if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                                all = all.wrapping_add((if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()).wrapping_sub(1))) != 0 { 1 } else { 0 }) as u32);
                                            }
                                        }
                                        if x < self.external.c.memory.get(cb.x1()).wrapping_sub(1) {
                                            all = all.wrapping_add((if self.external.c.memory.get(coeff.at(1)) != 0 { 1 } else { 0 }) as u32);
                                            if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                                all = all.wrapping_add((if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32) + 1)) != 0 { 1 } else { 0 }) as u32);
                                            }
                                            if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                                all = all.wrapping_add((if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()).wrapping_add(1))) != 0 { 1 } else { 0 }) as u32);
                                            }
                                        }
                                        if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                            all = all.wrapping_add((if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32))) != 0 { 1 } else { 0 }) as u32);
                                        }
                                        if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                            all = all.wrapping_add((if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()))) != 0 { 1 } else { 0 }) as u32);
                                        }
                                        cx = (if all != 0 { 15 } else { 14 }) as u32;
                                    } else {
                                        cx = 16;
                                    }
                                    bit = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), cx, self.external.c.memory.get(cb.stats()));
                                    if self.external.c.memory.get(coeff) < 0 {
                                        self.external.c.memory.set(coeff, (self.external.c.memory.get(coeff) << 1) - bit);
                                    } else {
                                        self.external.c.memory.set(coeff, (self.external.c.memory.get(coeff) << 1) + bit);
                                    }
                                    self.external.c.memory.set(touched, 1);
                                }
                                y1 = y1.wrapping_add(1);
                                coeff = coeff.at(self.external.c.memory.get(tileComp.w()));
                                touched = touched.at(self.external.c.memory.get(resLevel.cbW()));
                            }
                            x = x.wrapping_add(1);
                            coeff1 = coeff1.at(1);
                            touched1 = touched1.at(1);
                        }
                        y0 = y0.wrapping_add(4);
                        coeff0 = coeff0.at(4_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())));
                        touched0 = touched0.at(4_i32 << self.external.c.memory.get(resLevel.codeBlockW()));
                    }
                    self.external.c.memory.set(cb.nextPass(), self.external.c.memory.get(cb.nextPass()).wrapping_add(1));
                }
                2 => {
                    y0 = self.external.c.memory.get(cb.y0());
                    coeff0 = self.external.c.memory.get(cb.coeffs());
                    touched0 = self.external.c.memory.get(cb.touched());
                    while y0 < self.external.c.memory.get(cb.y1()) {
                        x = self.external.c.memory.get(cb.x0());
                        coeff1 = coeff0;
                        touched1 = touched0;
                        while x < self.external.c.memory.get(cb.x1()) {
                            y1 = 0;
                            if y0.wrapping_add(3) < self.external.c.memory.get(cb.y1()) && self.external.c.memory.get(touched1) == 0 && self.external.c.memory.get(touched1.at(self.external.c.memory.get(resLevel.cbW()))) == 0 && self.external.c.memory.get(touched1.at(2_u32.wrapping_mul(self.external.c.memory.get(resLevel.cbW())))) == 0 && self.external.c.memory.get(touched1.at(3_u32.wrapping_mul(self.external.c.memory.get(resLevel.cbW())))) == 0 && (x == self.external.c.memory.get(cb.x0()) || y0 == self.external.c.memory.get(cb.y0()) || self.external.c.memory.get(coeff1.at(-(self.external.c.memory.get(tileComp.w()) as i32) - 1)) == 0) && (y0 == self.external.c.memory.get(cb.y0()) || self.external.c.memory.get(coeff1.at(-(self.external.c.memory.get(tileComp.w()) as i32))) == 0) && (x == self.external.c.memory.get(cb.x1()).wrapping_sub(1) || y0 == self.external.c.memory.get(cb.y0()) || self.external.c.memory.get(coeff1.at(-(self.external.c.memory.get(tileComp.w()) as i32) + 1)) == 0) && (x == self.external.c.memory.get(cb.x0()) || self.external.c.memory.get(coeff1.at(-1)) == 0 && self.external.c.memory.get(coeff1.at(self.external.c.memory.get(tileComp.w()).wrapping_sub(1))) == 0 && self.external.c.memory.get(coeff1.at(2_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())).wrapping_sub(1))) == 0 && self.external.c.memory.get(coeff1.at(3_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())).wrapping_sub(1))) == 0) && (x == self.external.c.memory.get(cb.x1()).wrapping_sub(1) || self.external.c.memory.get(coeff1.at(1)) == 0 && self.external.c.memory.get(coeff1.at(self.external.c.memory.get(tileComp.w()).wrapping_add(1))) == 0 && self.external.c.memory.get(coeff1.at(2_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())).wrapping_add(1))) == 0 && self.external.c.memory.get(coeff1.at(3_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())).wrapping_add(1))) == 0) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 != 0 || (x == self.external.c.memory.get(cb.x0()) || y0.wrapping_add(4) == self.external.c.memory.get(cb.y1()) || self.external.c.memory.get(coeff1.at(4_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())).wrapping_sub(1))) == 0) && (y0.wrapping_add(4) == self.external.c.memory.get(cb.y1()) || self.external.c.memory.get(coeff1.at(4_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())))) == 0) && (x == self.external.c.memory.get(cb.x1()).wrapping_sub(1) || y0.wrapping_add(4) == self.external.c.memory.get(cb.y1()) || self.external.c.memory.get(coeff1.at(4_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())).wrapping_add(1))) == 0)) {
                                if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), 17, self.external.c.memory.get(cb.stats())) != 0 {
                                    y1 = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), 18, self.external.c.memory.get(cb.stats())) as u32;
                                    y1 = y1 << 1 | self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), 18, self.external.c.memory.get(cb.stats())) as u32;
                                    coeff = coeff1.at(y1.wrapping_mul(self.external.c.memory.get(tileComp.w())));
                                    cx = self.external.c.memory.get(self.external.c.signContext.at(2).elements().at(2).elements());
                                    xorBit = self.external.c.memory.get(self.external.c.signContext.at(2).elements().at(2).elements().at(1));
                                    if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), cx, self.external.c.memory.get(cb.stats())) as u32 ^ xorBit != 0 {
                                        self.external.c.memory.set(coeff, -1);
                                    } else {
                                        self.external.c.memory.set(coeff, 1);
                                    }
                                    y1 = y1.wrapping_add(1);
                                } else {
                                    y1 = 4;
                                }
                            }
                            coeff = coeff1.at(y1.wrapping_mul(self.external.c.memory.get(tileComp.w())));
                            touched = touched1.at(y1 << self.external.c.memory.get(resLevel.codeBlockW()));
                            while y1 < 4 && y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()) {
                                if self.external.c.memory.get(touched) == 0 {
                                    diag = 0;
                                    vert = diag;
                                    horiz = vert;
                                    vertSign = 2;
                                    horizSign = vertSign;
                                    if x > self.external.c.memory.get(cb.x0()) {
                                        if self.external.c.memory.get(coeff.at(-1)) != 0 {
                                            horiz = horiz.wrapping_add(1);
                                            horizSign += if self.external.c.memory.get(coeff.at(-1)) < 0 { -1 } else { 1 };
                                        }
                                        if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                            diag = diag.wrapping_add((if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32) - 1)) != 0 { 1 } else { 0 }) as u32);
                                        }
                                        if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                            diag = diag.wrapping_add((if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()).wrapping_sub(1))) != 0 { 1 } else { 0 }) as u32);
                                        }
                                    }
                                    if x < self.external.c.memory.get(cb.x1()).wrapping_sub(1) {
                                        if self.external.c.memory.get(coeff.at(1)) != 0 {
                                            horiz = horiz.wrapping_add(1);
                                            horizSign += if self.external.c.memory.get(coeff.at(1)) < 0 { -1 } else { 1 };
                                        }
                                        if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                            diag = diag.wrapping_add((if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32) + 1)) != 0 { 1 } else { 0 }) as u32);
                                        }
                                        if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                            diag = diag.wrapping_add((if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()).wrapping_add(1))) != 0 { 1 } else { 0 }) as u32);
                                        }
                                    }
                                    if y0.wrapping_add(y1) > self.external.c.memory.get(cb.y0()) {
                                        if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32))) != 0 {
                                            vert = vert.wrapping_add(1);
                                            vertSign += if self.external.c.memory.get(coeff.at(-(self.external.c.memory.get(tileComp.w()) as i32))) < 0 { -1 } else { 1 };
                                        }
                                    }
                                    if y0.wrapping_add(y1) < self.external.c.memory.get(cb.y1()).wrapping_sub(1) && (self.external.c.memory.get(tileComp.codeBlockStyle()) & 8 == 0 || y1 < 3) {
                                        if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()))) != 0 {
                                            vert = vert.wrapping_add(1);
                                            vertSign += if self.external.c.memory.get(coeff.at(self.external.c.memory.get(tileComp.w()))) < 0 { -1 } else { 1 };
                                        }
                                    }
                                    cx = self.external.c.memory.get(self.external.c.sigPropContext.at(horiz).elements().at(vert).elements().at(diag).elements().at(if res == 0 { 1 } else { sb }));
                                    if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), cx, self.external.c.memory.get(cb.stats())) != 0 {
                                        cx = self.external.c.memory.get(self.external.c.signContext.at(horizSign).elements().at(vertSign).elements());
                                        xorBit = self.external.c.memory.get(self.external.c.signContext.at(horizSign).elements().at(vertSign).elements().at(1));
                                        if self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), cx, self.external.c.memory.get(cb.stats())) as u32 ^ xorBit != 0 {
                                            self.external.c.memory.set(coeff, -1);
                                        } else {
                                            self.external.c.memory.set(coeff, 1);
                                        }
                                    }
                                } else {
                                    self.external.c.memory.set(touched, 0);
                                }
                                y1 = y1.wrapping_add(1);
                                coeff = coeff.at(self.external.c.memory.get(tileComp.w()));
                                touched = touched.at(self.external.c.memory.get(resLevel.cbW()));
                            }
                            x = x.wrapping_add(1);
                            coeff1 = coeff1.at(1);
                            touched1 = touched1.at(1);
                        }
                        y0 = y0.wrapping_add(4);
                        coeff0 = coeff0.at(4_u32.wrapping_mul(self.external.c.memory.get(tileComp.w())));
                        touched0 = touched0.at(4_i32 << self.external.c.memory.get(resLevel.codeBlockW()));
                    }
                    self.external.c.memory.set(cb.len(), self.external.c.memory.get(cb.len()).wrapping_add(1));
                    if self.external.c.memory.get(tileComp.codeBlockStyle()) & 32 != 0 {
                        segSym = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), 18, self.external.c.memory.get(cb.stats())) << 3;
                        let value_3 = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), 18, self.external.c.memory.get(cb.stats())) << 2;
                        segSym |= value_3;
                        let value_4 = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), 18, self.external.c.memory.get(cb.stats())) << 1;
                        segSym |= value_4;
                        let value_5 = self.JArithmeticDecoder_decodeBit(self.external.c.memory.get(cb.arithDecoder()), 18, self.external.c.memory.get(cb.stats()));
                        segSym |= value_5;
                        if segSym != 10 {
                            let value_6 = self.Stream_getPos_virtual(this.cast::<FilterStream>().cast::<Stream>());
                            self.c_error(0, value_6, c!(b"Missing or invalid segmentation symbol in JPX stream"), &[]);
                        }
                    }
                    self.external.c.memory.set(cb.nextPass(), 0);
                }
                _ => {}
            }
            if self.external.c.memory.get(tileComp.codeBlockStyle()) & 2 != 0 {
                self.JArithmeticDecoderStats_reset(self.external.c.memory.get(cb.stats()));
                self.JArithmeticDecoderStats_setEntry(self.external.c.memory.get(cb.stats()), 0, 4, 0);
                self.JArithmeticDecoderStats_setEntry(self.external.c.memory.get(cb.stats()), 17, 3, 0);
                self.JArithmeticDecoderStats_setEntry(self.external.c.memory.get(cb.stats()), 18, 46, 0);
            }
            if self.external.c.memory.get(tileComp.codeBlockStyle()) & 4 != 0 {
                self.JArithmeticDecoder_cleanup(self.external.c.memory.get(cb.arithDecoder()));
            }
            i = i.wrapping_add(1);
        }
        self.JArithmeticDecoder_cleanup(self.external.c.memory.get(cb.arithDecoder()));
        1
    }

    fn JPXStream_inverseTransform1D(&mut self, this: Ptr<JPXStream>, tileComp: Ptr<JPXTileComp>, data: Ptr<i32>, offset: u32, n: u32) {
        let mut end: u32 = 0;
        let mut i: u32 = 0;
        if n == 1 {
            if offset == 4 {
                self.external.c.memory.set(data, self.external.c.memory.get(data) >> 1);
            }
        } else {
            end = offset.wrapping_add(n);
            self.external.c.memory.set(data.at(end), self.external.c.memory.get(data.at(end.wrapping_sub(2))));
            if n == 2 {
                self.external.c.memory.set(data.at(end.wrapping_add(1)), self.external.c.memory.get(data.at(offset.wrapping_add(1))));
                self.external.c.memory.set(data.at(end.wrapping_add(2)), self.external.c.memory.get(data.at(offset)));
                self.external.c.memory.set(data.at(end.wrapping_add(3)), self.external.c.memory.get(data.at(offset.wrapping_add(1))));
            } else {
                self.external.c.memory.set(data.at(end.wrapping_add(1)), self.external.c.memory.get(data.at(end.wrapping_sub(3))));
                if n == 3 {
                    self.external.c.memory.set(data.at(end.wrapping_add(2)), self.external.c.memory.get(data.at(offset.wrapping_add(1))));
                    self.external.c.memory.set(data.at(end.wrapping_add(3)), self.external.c.memory.get(data.at(offset.wrapping_add(2))));
                } else {
                    self.external.c.memory.set(data.at(end.wrapping_add(2)), self.external.c.memory.get(data.at(end.wrapping_sub(4))));
                    if n == 4 {
                        self.external.c.memory.set(data.at(end.wrapping_add(3)), self.external.c.memory.get(data.at(offset.wrapping_add(1))));
                    } else {
                        self.external.c.memory.set(data.at(end.wrapping_add(3)), self.external.c.memory.get(data.at(end.wrapping_sub(5))));
                    }
                }
            }
            self.external.c.memory.set(data.at(offset.wrapping_sub(1)), self.external.c.memory.get(data.at(offset.wrapping_add(1))));
            self.external.c.memory.set(data.at(offset.wrapping_sub(2)), self.external.c.memory.get(data.at(offset.wrapping_add(2))));
            self.external.c.memory.set(data.at(offset.wrapping_sub(3)), self.external.c.memory.get(data.at(offset.wrapping_add(3))));
            if offset == 4 {
                self.external.c.memory.set(data, self.external.c.memory.get(data.at(offset.wrapping_add(4))));
            }
            if self.external.c.memory.get(tileComp.transform()) == 0 {
                i = 1;
                while i <= end.wrapping_add(2) {
                    self.external.c.memory.set(data.at(i), (1.2301741049140009 * self.external.c.memory.get(data.at(i)) as f64) as i32);
                    i = i.wrapping_add(2);
                }
                i = 0;
                while i <= end.wrapping_add(3) {
                    self.external.c.memory.set(data.at(i), (1.0 / 1.2301741049140009 * self.external.c.memory.get(data.at(i)) as f64) as i32);
                    i = i.wrapping_add(2);
                }
                i = 1;
                while i <= end.wrapping_add(2) {
                    self.external.c.memory.set(data.at(i), (self.external.c.memory.get(data.at(i)) as f64 - 0.443506852043971 * (self.external.c.memory.get(data.at(i.wrapping_sub(1))) + self.external.c.memory.get(data.at(i.wrapping_add(1)))) as f64) as i32);
                    i = i.wrapping_add(2);
                }
                i = 2;
                while i <= end.wrapping_add(1) {
                    self.external.c.memory.set(data.at(i), (self.external.c.memory.get(data.at(i)) as f64 - 0.88291107553093395 * (self.external.c.memory.get(data.at(i.wrapping_sub(1))) + self.external.c.memory.get(data.at(i.wrapping_add(1)))) as f64) as i32);
                    i = i.wrapping_add(2);
                }
                i = 3;
                while i <= end {
                    self.external.c.memory.set(data.at(i), (self.external.c.memory.get(data.at(i)) as f64 - -0.052980118572960998 * (self.external.c.memory.get(data.at(i.wrapping_sub(1))) + self.external.c.memory.get(data.at(i.wrapping_add(1)))) as f64) as i32);
                    i = i.wrapping_add(2);
                }
                i = 4;
                while i <= end.wrapping_sub(1) {
                    self.external.c.memory.set(data.at(i), (self.external.c.memory.get(data.at(i)) as f64 - -1.5861343420599241 * (self.external.c.memory.get(data.at(i.wrapping_sub(1))) + self.external.c.memory.get(data.at(i.wrapping_add(1)))) as f64) as i32);
                    i = i.wrapping_add(2);
                }
            } else {
                i = 3;
                while i <= end {
                    let place = data.at(i);
                    self.external.c.memory.set(place, self.external.c.memory.get(place) - (self.external.c.memory.get(data.at(i.wrapping_sub(1))) + self.external.c.memory.get(data.at(i.wrapping_add(1))) + 2 >> 2));
                    i = i.wrapping_add(2);
                }
                i = 4;
                while i < end {
                    let place_2 = data.at(i);
                    self.external.c.memory.set(place_2, self.external.c.memory.get(place_2) + (self.external.c.memory.get(data.at(i.wrapping_sub(1))) + self.external.c.memory.get(data.at(i.wrapping_add(1))) >> 1));
                    i = i.wrapping_add(2);
                }
            }
        }
    }
}
