//! From `JArithmeticDecoder`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    pub(crate) fn JArithmeticDecoder_delete(&mut self, object: Ptr<JArithmeticDecoder>) {
        if !object.is_null() {
            self.JArithmeticDecoder_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn JArithmeticDecoderStats_delete(&mut self, object: Ptr<JArithmeticDecoderStats>) {
        if !object.is_null() {
            self.JArithmeticDecoderStats_drop(object);
            self.external.c.memory.free(object.cast::<Void>());
        }
    }

    pub(crate) fn JArithmeticDecoder_setStream(&mut self, this: Ptr<JArithmeticDecoder>, strA: Ptr<Stream>) {
        self.external.c.memory.set(this.str(), strA);
        self.external.c.memory.set(this.dataLen(), 0);
        self.external.c.memory.set(this.limitStream(), 0);
    }

    fn JArithmeticDecoder_drop(&mut self, this: Ptr<JArithmeticDecoder>) {
        self.JArithmeticDecoder_cleanup(this);
    }

    fn JArithmeticDecoderStats_drop(&mut self, this: Ptr<JArithmeticDecoderStats>) {
        self.gfree(self.external.c.memory.get(this.cxTab()).cast::<Void>());
    }

    pub(crate) fn JArithmeticDecoder_new(&mut self) -> Ptr<JArithmeticDecoder> {
        let made: Ptr<JArithmeticDecoder> = self.external.c.memory.malloc(48).cast::<JArithmeticDecoder>();
        self.JArithmeticDecoder_init(made);
        made
    }

    pub(crate) fn JArithmeticDecoderStats_new(&mut self, contextSizeA: i32) -> Ptr<JArithmeticDecoderStats> {
        let made: Ptr<JArithmeticDecoderStats> = self.external.c.memory.malloc(16).cast::<JArithmeticDecoderStats>();
        self.JArithmeticDecoderStats_init(made, contextSizeA);
        made
    }

    pub(crate) fn JArithmeticDecoder_resetByteCounter(&mut self, this: Ptr<JArithmeticDecoder>) {
        self.external.c.memory.set(this.nBytesRead(), 0);
    }

    pub(crate) fn JArithmeticDecoder_getByteCounter(&mut self, this: Ptr<JArithmeticDecoder>) -> u32 {
        self.external.c.memory.get(this.nBytesRead())
    }

    pub(crate) fn JArithmeticDecoder_cleanup(&mut self, this: Ptr<JArithmeticDecoder>) {
        if self.external.c.memory.get(this.limitStream()) != 0 {
            while self.external.c.memory.get(this.dataLen()) > 0 {
                self.external.c.memory.set(this.readBuf(), -1);
                let value = self.JArithmeticDecoder_readByte(this) as i32;
                self.external.c.memory.set(this.readBuf(), value);
            }
        }
    }

    fn JArithmeticDecoder_init(&mut self, this: Ptr<JArithmeticDecoder>) {
        self.external.c.memory.set(this.str(), Ptr::null());
        self.external.c.memory.set(this.dataLen(), 0);
        self.external.c.memory.set(this.limitStream(), 0);
        self.external.c.memory.set(this.nBytesRead(), 0);
        self.external.c.memory.set(this.readBuf(), -1);
    }

    fn JArithmeticDecoderStats_init(&mut self, this: Ptr<JArithmeticDecoderStats>, contextSizeA: i32) {
        self.external.c.memory.set(this.contextSize(), contextSizeA);
        let value = self.gmallocn(self.external.c.memory.get(this.contextSize()), 1).cast::<u8>();
        self.external.c.memory.set(this.cxTab(), value);
        self.JArithmeticDecoderStats_reset(this);
    }

    pub(crate) fn JArithmeticDecoder_start(&mut self, this: Ptr<JArithmeticDecoder>) {
        let value = self.JArithmeticDecoder_readByte(this);
        self.external.c.memory.set(this.buf0(), value);
        let value_2 = self.JArithmeticDecoder_readByte(this);
        self.external.c.memory.set(this.buf1(), value_2);
        self.external.c.memory.set(this.c(), (self.external.c.memory.get(this.buf0()) ^ 255) << 16);
        self.JArithmeticDecoder_byteIn(this);
        self.external.c.memory.set(this.c(), self.external.c.memory.get(this.c()) << 7);
        self.external.c.memory.set(this.ct(), self.external.c.memory.get(this.ct()) - 7);
        self.external.c.memory.set(this.a(), 2147483648);
    }

    pub(crate) fn JArithmeticDecoder_decodeInt(&mut self, this: Ptr<JArithmeticDecoder>, x: Ptr<i32>, stats: Ptr<JArithmeticDecoderStats>) -> i32 {
        let mut s: i32 = 0;
        let mut v: u32 = 0;
        let mut i: i32 = 0;
        self.external.c.memory.set(this.prev(), 1);
        s = self.JArithmeticDecoder_decodeIntBit(this, stats);
        if self.JArithmeticDecoder_decodeIntBit(this, stats) != 0 {
            if self.JArithmeticDecoder_decodeIntBit(this, stats) != 0 {
                if self.JArithmeticDecoder_decodeIntBit(this, stats) != 0 {
                    if self.JArithmeticDecoder_decodeIntBit(this, stats) != 0 {
                        if self.JArithmeticDecoder_decodeIntBit(this, stats) != 0 {
                            v = 0;
                            i = 0;
                            while i < 32 {
                                v = v << 1 | self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
                                i += 1;
                            }
                            v = v.wrapping_add(4436);
                        } else {
                            v = 0;
                            i = 0;
                            while i < 12 {
                                v = v << 1 | self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
                                i += 1;
                            }
                            v = v.wrapping_add(340);
                        }
                    } else {
                        v = 0;
                        i = 0;
                        while i < 8 {
                            v = v << 1 | self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
                            i += 1;
                        }
                        v = v.wrapping_add(84);
                    }
                } else {
                    v = 0;
                    i = 0;
                    while i < 6 {
                        v = v << 1 | self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
                        i += 1;
                    }
                    v = v.wrapping_add(20);
                }
            } else {
                v = self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
                v = v << 1 | self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
                v = v << 1 | self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
                v = v << 1 | self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
                v = v.wrapping_add(4);
            }
        } else {
            v = self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
            v = v << 1 | self.JArithmeticDecoder_decodeIntBit(this, stats) as u32;
        }
        if s != 0 {
            if v == 0 {
                return 0;
            }
            self.external.c.memory.set(x, -(v as i32));
        } else {
            self.external.c.memory.set(x, v as i32);
        }
        1
    }

    pub(crate) fn JArithmeticDecoder_decodeIAID(&mut self, this: Ptr<JArithmeticDecoder>, codeLen: u32, stats: Ptr<JArithmeticDecoderStats>) -> u32 {
        let mut i: u32 = 0;
        let mut bit: i32 = 0;
        self.external.c.memory.set(this.prev(), 1);
        i = 0;
        while i < codeLen {
            bit = self.JArithmeticDecoder_decodeBit(this, self.external.c.memory.get(this.prev()), stats);
            self.external.c.memory.set(this.prev(), self.external.c.memory.get(this.prev()) << 1 | bit as u32);
            i = i.wrapping_add(1);
        }
        self.external.c.memory.get(this.prev()).wrapping_sub((1_i32 << codeLen) as u32)
    }

    pub(crate) fn JArithmeticDecoderStats_copy(&mut self, this: Ptr<JArithmeticDecoderStats>) -> Ptr<JArithmeticDecoderStats> {
        let mut stats: Ptr<JArithmeticDecoderStats> = Ptr::null();
        stats = self.JArithmeticDecoderStats_new(self.external.c.memory.get(this.contextSize()));
        self.external.c.memory.memcpy(self.external.c.memory.get(stats.cxTab()).cast::<Void>(), self.external.c.memory.get(this.cxTab()).cast::<Void>(), self.external.c.memory.get(this.contextSize()) as u64);
        stats
    }

    fn JArithmeticDecoder_readByte(&mut self, this: Ptr<JArithmeticDecoder>) -> u32 {
        let mut x: u32 = 0;
        if self.external.c.memory.get(this.limitStream()) != 0 {
            if self.external.c.memory.get(this.readBuf()) >= 0 {
                x = self.external.c.memory.get(this.readBuf()) as u32;
                self.external.c.memory.set(this.readBuf(), -1);
                return x;
            }
            self.external.c.memory.set(this.dataLen(), self.external.c.memory.get(this.dataLen()) - 1);
            if self.external.c.memory.get(this.dataLen()) < 0 {
                return 255;
            }
        }
        self.external.c.memory.set(this.nBytesRead(), self.external.c.memory.get(this.nBytesRead()).wrapping_add(1));
        self.Stream_getChar_virtual(self.external.c.memory.get(this.str())) as u32 & 255
    }

    pub(crate) fn JArithmeticDecoderStats_reset(&mut self, this: Ptr<JArithmeticDecoderStats>) {
        self.external.c.memory.memset(self.external.c.memory.get(this.cxTab()).cast::<Void>(), 0, self.external.c.memory.get(this.contextSize()) as u64);
    }

    pub(crate) fn JArithmeticDecoderStats_getContextSize(&mut self, this: Ptr<JArithmeticDecoderStats>) -> i32 {
        self.external.c.memory.get(this.contextSize())
    }

    pub(crate) fn JArithmeticDecoderStats_copyFrom(&mut self, this: Ptr<JArithmeticDecoderStats>, stats: Ptr<JArithmeticDecoderStats>) {
        self.external.c.memory.memcpy(self.external.c.memory.get(this.cxTab()).cast::<Void>(), self.external.c.memory.get(stats.cxTab()).cast::<Void>(), self.external.c.memory.get(this.contextSize()) as u64);
    }

    fn JArithmeticDecoder_byteIn(&mut self, this: Ptr<JArithmeticDecoder>) {
        if self.external.c.memory.get(this.buf0()) == 255 {
            if self.external.c.memory.get(this.buf1()) > 143 {
                if self.external.c.memory.get(this.limitStream()) != 0 {
                    self.external.c.memory.set(this.buf0(), self.external.c.memory.get(this.buf1()));
                    let value = self.JArithmeticDecoder_readByte(this);
                    self.external.c.memory.set(this.buf1(), value);
                    self.external.c.memory.set(this.c(), self.external.c.memory.get(this.c()).wrapping_add(65280).wrapping_sub(self.external.c.memory.get(this.buf0()) << 8));
                }
                self.external.c.memory.set(this.ct(), 8);
            } else {
                self.external.c.memory.set(this.buf0(), self.external.c.memory.get(this.buf1()));
                let value_2 = self.JArithmeticDecoder_readByte(this);
                self.external.c.memory.set(this.buf1(), value_2);
                self.external.c.memory.set(this.c(), self.external.c.memory.get(this.c()).wrapping_add(65024).wrapping_sub(self.external.c.memory.get(this.buf0()) << 9));
                self.external.c.memory.set(this.ct(), 7);
            }
        } else {
            self.external.c.memory.set(this.buf0(), self.external.c.memory.get(this.buf1()));
            let value_3 = self.JArithmeticDecoder_readByte(this);
            self.external.c.memory.set(this.buf1(), value_3);
            self.external.c.memory.set(this.c(), self.external.c.memory.get(this.c()).wrapping_add(65280).wrapping_sub(self.external.c.memory.get(this.buf0()) << 8));
            self.external.c.memory.set(this.ct(), 8);
        }
    }

    fn JArithmeticDecoder_decodeIntBit(&mut self, this: Ptr<JArithmeticDecoder>, stats: Ptr<JArithmeticDecoderStats>) -> i32 {
        let mut bit: i32 = 0;
        bit = self.JArithmeticDecoder_decodeBit(this, self.external.c.memory.get(this.prev()), stats);
        if self.external.c.memory.get(this.prev()) < 256 {
            self.external.c.memory.set(this.prev(), self.external.c.memory.get(this.prev()) << 1 | bit as u32);
        } else {
            self.external.c.memory.set(this.prev(), (self.external.c.memory.get(this.prev()) << 1 | bit as u32) & 511 | 256);
        }
        bit
    }

    pub(crate) fn JArithmeticDecoder_decodeBit(&mut self, this: Ptr<JArithmeticDecoder>, context: u32, stats: Ptr<JArithmeticDecoderStats>) -> i32 {
        let mut bit: i32 = 0;
        let mut qe: u32 = 0;
        let mut iCX: i32 = 0;
        let mut mpsCX: i32 = 0;
        iCX = self.external.c.memory.get(self.external.c.memory.get(stats.cxTab()).at(context)) as i32 >> 1;
        mpsCX = self.external.c.memory.get(self.external.c.memory.get(stats.cxTab()).at(context)) as i32 & 1;
        qe = self.external.c.memory.get(self.external.c.JArithmeticDecoder_qeTab.at(iCX));
        self.external.c.memory.set(this.a(), self.external.c.memory.get(this.a()).wrapping_sub(qe));
        if self.external.c.memory.get(this.c()) < self.external.c.memory.get(this.a()) {
            if self.external.c.memory.get(this.a()) & 2147483648 != 0 {
                bit = mpsCX;
            } else {
                if self.external.c.memory.get(this.a()) < qe {
                    bit = 1 - mpsCX;
                    if self.external.c.memory.get(self.external.c.JArithmeticDecoder_switchTab.at(iCX)) != 0 {
                        self.external.c.memory.set(self.external.c.memory.get(stats.cxTab()).at(context), (self.external.c.memory.get(self.external.c.JArithmeticDecoder_nlpsTab.at(iCX)) << 1 | 1 - mpsCX) as u8);
                    } else {
                        self.external.c.memory.set(self.external.c.memory.get(stats.cxTab()).at(context), (self.external.c.memory.get(self.external.c.JArithmeticDecoder_nlpsTab.at(iCX)) << 1 | mpsCX) as u8);
                    }
                } else {
                    bit = mpsCX;
                    self.external.c.memory.set(self.external.c.memory.get(stats.cxTab()).at(context), (self.external.c.memory.get(self.external.c.JArithmeticDecoder_nmpsTab.at(iCX)) << 1 | mpsCX) as u8);
                }
                loop {
                    if self.external.c.memory.get(this.ct()) == 0 {
                        self.JArithmeticDecoder_byteIn(this);
                    }
                    self.external.c.memory.set(this.a(), self.external.c.memory.get(this.a()) << 1);
                    self.external.c.memory.set(this.c(), self.external.c.memory.get(this.c()) << 1);
                    self.external.c.memory.set(this.ct(), self.external.c.memory.get(this.ct()) - 1);
                    if self.external.c.memory.get(this.a()) & 2147483648 != 0 {
                        break;
                    }
                }
            }
        } else {
            self.external.c.memory.set(this.c(), self.external.c.memory.get(this.c()).wrapping_sub(self.external.c.memory.get(this.a())));
            if self.external.c.memory.get(this.a()) < qe {
                bit = mpsCX;
                self.external.c.memory.set(self.external.c.memory.get(stats.cxTab()).at(context), (self.external.c.memory.get(self.external.c.JArithmeticDecoder_nmpsTab.at(iCX)) << 1 | mpsCX) as u8);
            } else {
                bit = 1 - mpsCX;
                if self.external.c.memory.get(self.external.c.JArithmeticDecoder_switchTab.at(iCX)) != 0 {
                    self.external.c.memory.set(self.external.c.memory.get(stats.cxTab()).at(context), (self.external.c.memory.get(self.external.c.JArithmeticDecoder_nlpsTab.at(iCX)) << 1 | 1 - mpsCX) as u8);
                } else {
                    self.external.c.memory.set(self.external.c.memory.get(stats.cxTab()).at(context), (self.external.c.memory.get(self.external.c.JArithmeticDecoder_nlpsTab.at(iCX)) << 1 | mpsCX) as u8);
                }
            }
            self.external.c.memory.set(this.a(), qe);
            loop {
                if self.external.c.memory.get(this.ct()) == 0 {
                    self.JArithmeticDecoder_byteIn(this);
                }
                self.external.c.memory.set(this.a(), self.external.c.memory.get(this.a()) << 1);
                self.external.c.memory.set(this.c(), self.external.c.memory.get(this.c()) << 1);
                self.external.c.memory.set(this.ct(), self.external.c.memory.get(this.ct()) - 1);
                if self.external.c.memory.get(this.a()) & 2147483648 != 0 {
                    break;
                }
            }
        }
        bit
    }

    pub(crate) fn JArithmeticDecoder_restart(&mut self, this: Ptr<JArithmeticDecoder>, dataLenA: i32) {
        let mut cAdd: u32 = 0;
        let mut prevFF: i32 = 0;
        let mut k: i32 = 0;
        let mut nBits: i32 = 0;
        if self.external.c.memory.get(this.dataLen()) >= 0 {
            self.external.c.memory.set(this.dataLen(), dataLenA);
        } else if self.external.c.memory.get(this.dataLen()) == -1 {
            self.external.c.memory.set(this.dataLen(), dataLenA);
            let value = self.JArithmeticDecoder_readByte(this);
            self.external.c.memory.set(this.buf1(), value);
        } else {
            k = (-self.external.c.memory.get(this.dataLen()) - 1) * 8 - self.external.c.memory.get(this.ct());
            self.external.c.memory.set(this.dataLen(), dataLenA);
            cAdd = 0;
            prevFF = 0;
            while k > 0 {
                let value_2 = self.JArithmeticDecoder_readByte(this);
                self.external.c.memory.set(this.buf0(), value_2);
                if prevFF != 0 {
                    cAdd = cAdd.wrapping_add(65024_u32.wrapping_sub(self.external.c.memory.get(this.buf0()) << 9));
                    nBits = 7;
                } else {
                    cAdd = cAdd.wrapping_add(65280_u32.wrapping_sub(self.external.c.memory.get(this.buf0()) << 8));
                    nBits = 8;
                }
                prevFF = i32::from(self.external.c.memory.get(this.buf0()) == 255);
                if k > nBits {
                    cAdd <<= nBits;
                    k -= nBits;
                } else {
                    cAdd <<= k;
                    self.external.c.memory.set(this.ct(), nBits - k);
                    k = 0;
                }
            }
            self.external.c.memory.set(this.c(), self.external.c.memory.get(this.c()).wrapping_add(cAdd));
            let value_3 = self.JArithmeticDecoder_readByte(this);
            self.external.c.memory.set(this.buf1(), value_3);
        }
    }

    pub(crate) fn JArithmeticDecoder_setStream_2(&mut self, this: Ptr<JArithmeticDecoder>, strA: Ptr<Stream>, dataLenA: i32) {
        self.external.c.memory.set(this.str(), strA);
        self.external.c.memory.set(this.dataLen(), dataLenA);
        self.external.c.memory.set(this.limitStream(), 1);
    }

    pub(crate) fn JArithmeticDecoderStats_setEntry(&mut self, this: Ptr<JArithmeticDecoderStats>, cx: u32, i: i32, mps: i32) {
        self.external.c.memory.set(self.external.c.memory.get(this.cxTab()).at(cx), ((i << 1) + mps) as u8);
    }
}
