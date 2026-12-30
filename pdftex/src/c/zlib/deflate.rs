//! From `deflate`.

use crate::Tex;
use crate::c::memory::*;
use crate::c::texts::*;
use crate::c::records::*;
use crate::c::state::*;
use crate::c::dispatch::*;

impl Tex {
    fn slide_hash(&mut self, s: Ptr<InternalState>) {
        let mut n: u32 = 0;
        let mut m: u32 = 0;
        let mut p: Ptr<u16> = Ptr::null();
        let wsize: u32 = self.external.c.memory.get(s.w_size());
        n = self.external.c.memory.get(s.hash_size());
        p = self.external.c.memory.get(s.head()).at(n);
        loop {
            p = p.at(-1);
            m = self.external.c.memory.get(p) as u32;
            self.external.c.memory.set(p, (if m >= wsize { m.wrapping_sub(wsize) } else { 0 }) as u16);
            n = n.wrapping_sub(1);
            if n == 0 {
                break;
            }
        }
        n = wsize;
        p = self.external.c.memory.get(s.prev()).at(n);
        loop {
            p = p.at(-1);
            m = self.external.c.memory.get(p) as u32;
            self.external.c.memory.set(p, (if m >= wsize { m.wrapping_sub(wsize) } else { 0 }) as u16);
            n = n.wrapping_sub(1);
            if n == 0 {
                break;
            }
        }
    }

    pub(crate) fn deflateInit_(&mut self, strm: Ptr<ZStreamS>, level: i32, version: Ptr<i8>, stream_size: i32) -> i32 {
        self.deflateInit2_(strm, level, 8, 15, 8, 0, version, stream_size)
    }

    fn deflateInit2_(&mut self, strm: Ptr<ZStreamS>, mut level: i32, method: i32, mut windowBits: i32, memLevel: i32, strategy: i32, version: Ptr<i8>, stream_size: i32) -> i32 {
        let mut s: Ptr<InternalState> = Ptr::null();
        let mut wrap: i32 = 1;
        if version.is_null() || self.external.c.memory.get(version) as i32 != self.external.c.memory.get(self.external.c.deflateInit2__my_version) as i32 || stream_size as u64 != 112 {
            return -6;
        }
        if strm.is_null() {
            return -2;
        }
        self.external.c.memory.set(strm.msg(), Ptr::null());
        if self.external.c.memory.get(strm.zalloc()).is_null() {
            self.external.c.memory.set(strm.zalloc(), ZCALLOC);
            self.external.c.memory.set(strm.opaque(), Ptr::null());
        }
        if self.external.c.memory.get(strm.zfree()).is_null() {
            self.external.c.memory.set(strm.zfree(), ZCFREE);
        }
        if level == -1 {
            level = 6;
        }
        if windowBits < 0 {
            wrap = 0;
            if windowBits < -15 {
                return -2;
            }
            windowBits = -windowBits;
        } else if windowBits > 15 {
            wrap = 2;
            windowBits -= 16;
        }
        if memLevel < 1 || memLevel > 9 || method != 8 || windowBits < 8 || windowBits > 15 || level < 0 || level > 9 || strategy < 0 || strategy > 4 || windowBits == 8 && wrap != 1 {
            return -2;
        }
        if windowBits == 8 {
            windowBits = 9;
        }
        s = self.call_18(self.external.c.memory.get(strm.zalloc()), self.external.c.memory.get(strm.opaque()), 1, 5952).cast::<InternalState>();
        if s.is_null() {
            return -4;
        }
        self.external.c.memory.set(strm.state(), s);
        self.external.c.memory.set(s.strm(), strm);
        self.external.c.memory.set(s.status(), 42);
        self.external.c.memory.set(s.wrap(), wrap);
        self.external.c.memory.set(s.gzhead(), Ptr::null());
        self.external.c.memory.set(s.w_bits(), windowBits as u32);
        self.external.c.memory.set(s.w_size(), (1_i32 << self.external.c.memory.get(s.w_bits())) as u32);
        self.external.c.memory.set(s.w_mask(), self.external.c.memory.get(s.w_size()).wrapping_sub(1));
        self.external.c.memory.set(s.hash_bits(), (memLevel as u32).wrapping_add(7));
        self.external.c.memory.set(s.hash_size(), (1_i32 << self.external.c.memory.get(s.hash_bits())) as u32);
        self.external.c.memory.set(s.hash_mask(), self.external.c.memory.get(s.hash_size()).wrapping_sub(1));
        self.external.c.memory.set(s.hash_shift(), self.external.c.memory.get(s.hash_bits()).wrapping_add(3).wrapping_sub(1) / 3);
        let value = self.call_18(self.external.c.memory.get(strm.zalloc()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(s.w_size()), 2).cast::<u8>();
        self.external.c.memory.set(s.window(), value);
        let value_2 = self.call_18(self.external.c.memory.get(strm.zalloc()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(s.w_size()), 2).cast::<u16>();
        self.external.c.memory.set(s.prev(), value_2);
        let value_3 = self.call_18(self.external.c.memory.get(strm.zalloc()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(s.hash_size()), 2).cast::<u16>();
        self.external.c.memory.set(s.head(), value_3);
        self.external.c.memory.set(s.high_water(), 0);
        self.external.c.memory.set(s.lit_bufsize(), (1_i32 << memLevel + 6) as u32);
        let value_4 = self.call_18(self.external.c.memory.get(strm.zalloc()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(s.lit_bufsize()), 4).cast::<u8>();
        self.external.c.memory.set(s.pending_buf(), value_4);
        self.external.c.memory.set(s.pending_buf_size(), (self.external.c.memory.get(s.lit_bufsize()) as u64).wrapping_mul(4));
        if self.external.c.memory.get(s.window()).is_null() || self.external.c.memory.get(s.prev()).is_null() || self.external.c.memory.get(s.head()).is_null() || self.external.c.memory.get(s.pending_buf()).is_null() {
            self.external.c.memory.set(s.status(), 666);
            self.external.c.memory.set(strm.msg(), self.external.c.memory.get(self.external.c.z_errmsg.at(6)));
            self.deflateEnd(strm);
            return -4;
        }
        self.external.c.memory.set(s.sym_buf(), self.external.c.memory.get(s.pending_buf()).at(self.external.c.memory.get(s.lit_bufsize())));
        self.external.c.memory.set(s.sym_end(), self.external.c.memory.get(s.lit_bufsize()).wrapping_sub(1).wrapping_mul(3));
        self.external.c.memory.set(s.level(), level);
        self.external.c.memory.set(s.strategy(), strategy);
        self.external.c.memory.set(s.method(), method as u8);
        self.deflateReset(strm)
    }

    fn deflateStateCheck(&mut self, strm: Ptr<ZStreamS>) -> i32 {
        let mut s: Ptr<InternalState> = Ptr::null();
        if strm.is_null() || self.external.c.memory.get(strm.zalloc()).is_null() || self.external.c.memory.get(strm.zfree()).is_null() {
            return 1;
        }
        s = self.external.c.memory.get(strm.state());
        if s.is_null() || self.external.c.memory.get(s.strm()) != strm || self.external.c.memory.get(s.status()) != 42 && self.external.c.memory.get(s.status()) != 57 && self.external.c.memory.get(s.status()) != 69 && self.external.c.memory.get(s.status()) != 73 && self.external.c.memory.get(s.status()) != 91 && self.external.c.memory.get(s.status()) != 103 && self.external.c.memory.get(s.status()) != 113 && self.external.c.memory.get(s.status()) != 666 {
            return 1;
        }
        0
    }

    fn deflateResetKeep(&mut self, strm: Ptr<ZStreamS>) -> i32 {
        let mut s: Ptr<InternalState> = Ptr::null();
        if self.deflateStateCheck(strm) != 0 {
            return -2;
        }
        self.external.c.memory.set(strm.total_out(), 0);
        self.external.c.memory.set(strm.total_in(), 0);
        self.external.c.memory.set(strm.msg(), Ptr::null());
        self.external.c.memory.set(strm.data_type(), 2);
        s = self.external.c.memory.get(strm.state());
        self.external.c.memory.set(s.pending(), 0);
        self.external.c.memory.set(s.pending_out(), self.external.c.memory.get(s.pending_buf()));
        if self.external.c.memory.get(s.wrap()) < 0 {
            self.external.c.memory.set(s.wrap(), -self.external.c.memory.get(s.wrap()));
        }
        self.external.c.memory.set(s.status(), if self.external.c.memory.get(s.wrap()) == 2 { 57 } else { 42 });
        let value = if self.external.c.memory.get(s.wrap()) == 2 { self.crc32(0, Ptr::null(), 0) } else { self.adler32(0, Ptr::null(), 0) };
        self.external.c.memory.set(strm.adler(), value);
        self.external.c.memory.set(s.last_flush(), -2);
        self._tr_init(s);
        0
    }

    pub(crate) fn deflateReset(&mut self, strm: Ptr<ZStreamS>) -> i32 {
        let mut ret: i32 = 0;
        ret = self.deflateResetKeep(strm);
        if ret == 0 {
            self.lm_init(self.external.c.memory.get(strm.state()));
        }
        ret
    }

    fn putShortMSB(&mut self, s: Ptr<InternalState>, b: u32) {
        {
            let old = self.external.c.memory.get(s.pending());
            self.external.c.memory.set(s.pending(), old.wrapping_add(1));
            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), (b >> 8) as u8);
        }
        {
            let old_2 = self.external.c.memory.get(s.pending());
            self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), (b & 255) as u8);
        }
    }

    fn flush_pending(&mut self, strm: Ptr<ZStreamS>) {
        let mut len: u32 = 0;
        let s: Ptr<InternalState> = self.external.c.memory.get(strm.state());
        self._tr_flush_bits(s);
        len = self.external.c.memory.get(s.pending()) as u32;
        if len > self.external.c.memory.get(strm.avail_out()) {
            len = self.external.c.memory.get(strm.avail_out());
        }
        if len == 0 {
            return;
        }
        self.external.c.memory.memcpy(self.external.c.memory.get(strm.next_out()).cast::<Void>(), self.external.c.memory.get(s.pending_out()).cast::<Void>(), len as u64);
        self.external.c.memory.set(strm.next_out(), self.external.c.memory.get(strm.next_out()).at(len));
        self.external.c.memory.set(s.pending_out(), self.external.c.memory.get(s.pending_out()).at(len));
        self.external.c.memory.set(strm.total_out(), self.external.c.memory.get(strm.total_out()).wrapping_add(len as u64));
        self.external.c.memory.set(strm.avail_out(), self.external.c.memory.get(strm.avail_out()).wrapping_sub(len));
        self.external.c.memory.set(s.pending(), self.external.c.memory.get(s.pending()).wrapping_sub(len as u64));
        if self.external.c.memory.get(s.pending()) == 0 {
            self.external.c.memory.set(s.pending_out(), self.external.c.memory.get(s.pending_buf()));
        }
    }

    pub(crate) fn deflate(&mut self, strm: Ptr<ZStreamS>, flush: i32) -> i32 {
        let mut old_flush: i32 = 0;
        let mut s: Ptr<InternalState> = Ptr::null();
        if self.deflateStateCheck(strm) != 0 || flush > 5 || flush < 0 {
            return -2;
        }
        s = self.external.c.memory.get(strm.state());
        if self.external.c.memory.get(strm.next_out()).is_null() || self.external.c.memory.get(strm.avail_in()) != 0 && self.external.c.memory.get(strm.next_in()).is_null() || self.external.c.memory.get(s.status()) == 666 && flush != 4 {
            self.external.c.memory.set(strm.msg(), self.external.c.memory.get(self.external.c.z_errmsg.at(4)));
            return -2;
        }
        if self.external.c.memory.get(strm.avail_out()) == 0 {
            self.external.c.memory.set(strm.msg(), self.external.c.memory.get(self.external.c.z_errmsg.at(7)));
            return -5;
        }
        old_flush = self.external.c.memory.get(s.last_flush());
        self.external.c.memory.set(s.last_flush(), flush);
        if self.external.c.memory.get(s.pending()) != 0 {
            self.flush_pending(strm);
            if self.external.c.memory.get(strm.avail_out()) == 0 {
                self.external.c.memory.set(s.last_flush(), -1);
                return 0;
            }
        } else if self.external.c.memory.get(strm.avail_in()) == 0 && flush * 2 - (if flush > 4 { 9 } else { 0 }) <= old_flush * 2 - (if old_flush > 4 { 9 } else { 0 }) && flush != 4 {
            self.external.c.memory.set(strm.msg(), self.external.c.memory.get(self.external.c.z_errmsg.at(7)));
            return -5;
        }
        if self.external.c.memory.get(s.status()) == 666 && self.external.c.memory.get(strm.avail_in()) != 0 {
            self.external.c.memory.set(strm.msg(), self.external.c.memory.get(self.external.c.z_errmsg.at(7)));
            return -5;
        }
        if self.external.c.memory.get(s.status()) == 42 && self.external.c.memory.get(s.wrap()) == 0 {
            self.external.c.memory.set(s.status(), 113);
        }
        if self.external.c.memory.get(s.status()) == 42 {
            let mut header: u32 = 8_u32.wrapping_add(self.external.c.memory.get(s.w_bits()).wrapping_sub(8) << 4) << 8;
            let mut level_flags: u32 = 0;
            if self.external.c.memory.get(s.strategy()) >= 2 || self.external.c.memory.get(s.level()) < 2 {
                level_flags = 0;
            } else if self.external.c.memory.get(s.level()) < 6 {
                level_flags = 1;
            } else if self.external.c.memory.get(s.level()) == 6 {
                level_flags = 2;
            } else {
                level_flags = 3;
            }
            header |= level_flags << 6;
            if self.external.c.memory.get(s.strstart()) != 0 {
                header |= 32;
            }
            header = header.wrapping_add(31_u32.wrapping_sub(header % 31));
            self.putShortMSB(s, header);
            if self.external.c.memory.get(s.strstart()) != 0 {
                self.putShortMSB(s, (self.external.c.memory.get(strm.adler()) >> 16) as u32);
                self.putShortMSB(s, (self.external.c.memory.get(strm.adler()) & 65535) as u32);
            }
            let value = self.adler32(0, Ptr::null(), 0);
            self.external.c.memory.set(strm.adler(), value);
            self.external.c.memory.set(s.status(), 113);
            self.flush_pending(strm);
            if self.external.c.memory.get(s.pending()) != 0 {
                self.external.c.memory.set(s.last_flush(), -1);
                return 0;
            }
        }
        if self.external.c.memory.get(s.status()) == 57 {
            let value_2 = self.crc32(0, Ptr::null(), 0);
            self.external.c.memory.set(strm.adler(), value_2);
            {
                let old = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old), 31);
            }
            {
                let old_2 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_2.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_2), 139);
            }
            {
                let old_3 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_3.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_3), 8);
            }
            if self.external.c.memory.get(s.gzhead()).is_null() {
                {
                    let old_4 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_4.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_4), 0);
                }
                {
                    let old_5 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_5.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_5), 0);
                }
                {
                    let old_6 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_6.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_6), 0);
                }
                {
                    let old_7 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_7.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_7), 0);
                }
                {
                    let old_8 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_8.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_8), 0);
                }
                {
                    let old_9 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_9.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_9), (if self.external.c.memory.get(s.level()) == 9 { 2 } else { if self.external.c.memory.get(s.strategy()) >= 2 || self.external.c.memory.get(s.level()) < 2 { 4 } else { 0 } }) as u8);
                }
                {
                    let old_10 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_10.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_10), 3);
                }
                self.external.c.memory.set(s.status(), 113);
                self.flush_pending(strm);
                if self.external.c.memory.get(s.pending()) != 0 {
                    self.external.c.memory.set(s.last_flush(), -1);
                    return 0;
                }
            } else {
                {
                    let old_11 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_11.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_11), ((if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).text()) != 0 { 1 } else { 0 }) + (if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 { 2 } else { 0 }) + (if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).extra()).is_null() { 0 } else { 4 }) + (if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).name()).is_null() { 0 } else { 8 }) + (if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).comment()).is_null() { 0 } else { 16 })) as u8);
                }
                {
                    let old_12 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_12.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_12), (self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).time()) & 255) as u8);
                }
                {
                    let old_13 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_13.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_13), (self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).time()) >> 8 & 255) as u8);
                }
                {
                    let old_14 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_14.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_14), (self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).time()) >> 16 & 255) as u8);
                }
                {
                    let old_15 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_15.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_15), (self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).time()) >> 24 & 255) as u8);
                }
                {
                    let old_16 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_16.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_16), (if self.external.c.memory.get(s.level()) == 9 { 2 } else { if self.external.c.memory.get(s.strategy()) >= 2 || self.external.c.memory.get(s.level()) < 2 { 4 } else { 0 } }) as u8);
                }
                {
                    let old_17 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_17.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_17), (self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).os()) & 255) as u8);
                }
                if !self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).extra()).is_null() {
                    {
                        let old_18 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_18.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_18), (self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).extra_len()) & 255) as u8);
                    }
                    {
                        let old_19 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_19.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_19), (self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).extra_len()) >> 8 & 255) as u8);
                    }
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 {
                    let value_3 = self.crc32(self.external.c.memory.get(strm.adler()), self.external.c.memory.get(s.pending_buf()), self.external.c.memory.get(s.pending()) as u32);
                    self.external.c.memory.set(strm.adler(), value_3);
                }
                self.external.c.memory.set(s.gzindex(), 0);
                self.external.c.memory.set(s.status(), 69);
            }
        }
        if self.external.c.memory.get(s.status()) == 69 {
            if !self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).extra()).is_null() {
                let mut beg: u64 = self.external.c.memory.get(s.pending());
                let mut left: u32 = ((self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).extra_len()) & 65535) as u64).wrapping_sub(self.external.c.memory.get(s.gzindex())) as u32;
                while self.external.c.memory.get(s.pending()).wrapping_add(left as u64) > self.external.c.memory.get(s.pending_buf_size()) {
                    let copy: u32 = self.external.c.memory.get(s.pending_buf_size()).wrapping_sub(self.external.c.memory.get(s.pending())) as u32;
                    self.external.c.memory.memcpy(self.external.c.memory.get(s.pending_buf()).at(self.external.c.memory.get(s.pending())).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).extra()).at(self.external.c.memory.get(s.gzindex())).cast::<Void>(), copy as u64);
                    self.external.c.memory.set(s.pending(), self.external.c.memory.get(s.pending_buf_size()));
                    if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 && self.external.c.memory.get(s.pending()) > beg {
                        let value_4 = self.crc32(self.external.c.memory.get(strm.adler()), self.external.c.memory.get(s.pending_buf()).at(beg), self.external.c.memory.get(s.pending()).wrapping_sub(beg) as u32);
                        self.external.c.memory.set(strm.adler(), value_4);
                    }
                    self.external.c.memory.set(s.gzindex(), self.external.c.memory.get(s.gzindex()).wrapping_add(copy as u64));
                    self.flush_pending(strm);
                    if self.external.c.memory.get(s.pending()) != 0 {
                        self.external.c.memory.set(s.last_flush(), -1);
                        return 0;
                    }
                    beg = 0;
                    left = left.wrapping_sub(copy);
                }
                self.external.c.memory.memcpy(self.external.c.memory.get(s.pending_buf()).at(self.external.c.memory.get(s.pending())).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).extra()).at(self.external.c.memory.get(s.gzindex())).cast::<Void>(), left as u64);
                self.external.c.memory.set(s.pending(), self.external.c.memory.get(s.pending()).wrapping_add(left as u64));
                if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 && self.external.c.memory.get(s.pending()) > beg {
                    let value_5 = self.crc32(self.external.c.memory.get(strm.adler()), self.external.c.memory.get(s.pending_buf()).at(beg), self.external.c.memory.get(s.pending()).wrapping_sub(beg) as u32);
                    self.external.c.memory.set(strm.adler(), value_5);
                }
                self.external.c.memory.set(s.gzindex(), 0);
            }
            self.external.c.memory.set(s.status(), 73);
        }
        if self.external.c.memory.get(s.status()) == 73 {
            if !self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).name()).is_null() {
                let mut beg: u64 = self.external.c.memory.get(s.pending());
                let mut val: i32 = 0;
                loop {
                    if self.external.c.memory.get(s.pending()) == self.external.c.memory.get(s.pending_buf_size()) {
                        if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 && self.external.c.memory.get(s.pending()) > beg {
                            let value_6 = self.crc32(self.external.c.memory.get(strm.adler()), self.external.c.memory.get(s.pending_buf()).at(beg), self.external.c.memory.get(s.pending()).wrapping_sub(beg) as u32);
                            self.external.c.memory.set(strm.adler(), value_6);
                        }
                        self.flush_pending(strm);
                        if self.external.c.memory.get(s.pending()) != 0 {
                            self.external.c.memory.set(s.last_flush(), -1);
                            return 0;
                        }
                        beg = 0;
                    }
                    let old_20 = self.external.c.memory.get(s.gzindex());
                    self.external.c.memory.set(s.gzindex(), old_20.wrapping_add(1));
                    val = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).name()).at(old_20)) as i32;
                    {
                        let old_21 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_21.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_21), val as u8);
                    }
                    if val == 0 {
                        break;
                    }
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 && self.external.c.memory.get(s.pending()) > beg {
                    let value_7 = self.crc32(self.external.c.memory.get(strm.adler()), self.external.c.memory.get(s.pending_buf()).at(beg), self.external.c.memory.get(s.pending()).wrapping_sub(beg) as u32);
                    self.external.c.memory.set(strm.adler(), value_7);
                }
                self.external.c.memory.set(s.gzindex(), 0);
            }
            self.external.c.memory.set(s.status(), 91);
        }
        if self.external.c.memory.get(s.status()) == 91 {
            if !self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).comment()).is_null() {
                let mut beg: u64 = self.external.c.memory.get(s.pending());
                let mut val: i32 = 0;
                loop {
                    if self.external.c.memory.get(s.pending()) == self.external.c.memory.get(s.pending_buf_size()) {
                        if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 && self.external.c.memory.get(s.pending()) > beg {
                            let value_8 = self.crc32(self.external.c.memory.get(strm.adler()), self.external.c.memory.get(s.pending_buf()).at(beg), self.external.c.memory.get(s.pending()).wrapping_sub(beg) as u32);
                            self.external.c.memory.set(strm.adler(), value_8);
                        }
                        self.flush_pending(strm);
                        if self.external.c.memory.get(s.pending()) != 0 {
                            self.external.c.memory.set(s.last_flush(), -1);
                            return 0;
                        }
                        beg = 0;
                    }
                    let old_22 = self.external.c.memory.get(s.gzindex());
                    self.external.c.memory.set(s.gzindex(), old_22.wrapping_add(1));
                    val = self.external.c.memory.get(self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).comment()).at(old_22)) as i32;
                    {
                        let old_23 = self.external.c.memory.get(s.pending());
                        self.external.c.memory.set(s.pending(), old_23.wrapping_add(1));
                        self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_23), val as u8);
                    }
                    if val == 0 {
                        break;
                    }
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 && self.external.c.memory.get(s.pending()) > beg {
                    let value_9 = self.crc32(self.external.c.memory.get(strm.adler()), self.external.c.memory.get(s.pending_buf()).at(beg), self.external.c.memory.get(s.pending()).wrapping_sub(beg) as u32);
                    self.external.c.memory.set(strm.adler(), value_9);
                }
            }
            self.external.c.memory.set(s.status(), 103);
        }
        if self.external.c.memory.get(s.status()) == 103 {
            if self.external.c.memory.get(self.external.c.memory.get(s.gzhead()).hcrc()) != 0 {
                if self.external.c.memory.get(s.pending()).wrapping_add(2) > self.external.c.memory.get(s.pending_buf_size()) {
                    self.flush_pending(strm);
                    if self.external.c.memory.get(s.pending()) != 0 {
                        self.external.c.memory.set(s.last_flush(), -1);
                        return 0;
                    }
                }
                {
                    let old_24 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_24.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_24), (self.external.c.memory.get(strm.adler()) & 255) as u8);
                }
                {
                    let old_25 = self.external.c.memory.get(s.pending());
                    self.external.c.memory.set(s.pending(), old_25.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_25), (self.external.c.memory.get(strm.adler()) >> 8 & 255) as u8);
                }
                let value_10 = self.crc32(0, Ptr::null(), 0);
                self.external.c.memory.set(strm.adler(), value_10);
            }
            self.external.c.memory.set(s.status(), 113);
            self.flush_pending(strm);
            if self.external.c.memory.get(s.pending()) != 0 {
                self.external.c.memory.set(s.last_flush(), -1);
                return 0;
            }
        }
        if self.external.c.memory.get(strm.avail_in()) != 0 || self.external.c.memory.get(s.lookahead()) != 0 || flush != 0 && self.external.c.memory.get(s.status()) != 666 {
            let mut bstate: u32 = 0;
            bstate = if self.external.c.memory.get(s.level()) == 0 { self.deflate_stored(s, flush) } else { if self.external.c.memory.get(s.strategy()) == 2 { self.deflate_huff(s, flush) } else { if self.external.c.memory.get(s.strategy()) == 3 { self.deflate_rle(s, flush) } else { self.call_19(self.external.c.memory.get(self.external.c.configuration_table.at(self.external.c.memory.get(s.level())).func()), s, flush) } } };
            if bstate == 2 || bstate == 3 {
                self.external.c.memory.set(s.status(), 666);
            }
            if bstate == 0 || bstate == 2 {
                if self.external.c.memory.get(strm.avail_out()) == 0 {
                    self.external.c.memory.set(s.last_flush(), -1);
                }
                return 0;
            }
            if bstate == 1 {
                if flush == 1 {
                    self._tr_align(s);
                } else if flush != 5 {
                    self._tr_stored_block(s, Ptr::null(), 0, 0);
                    if flush == 3 {
                        self.external.c.memory.set(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.hash_size()).wrapping_sub(1)), 0);
                        self.external.c.memory.memset(self.external.c.memory.get(s.head()).cast::<u8>().cast::<Void>(), 0, (self.external.c.memory.get(s.hash_size()).wrapping_sub(1) as u64).wrapping_mul(2));
                        if self.external.c.memory.get(s.lookahead()) == 0 {
                            self.external.c.memory.set(s.strstart(), 0);
                            self.external.c.memory.set(s.block_start(), 0);
                            self.external.c.memory.set(s.insert(), 0);
                        }
                    }
                }
                self.flush_pending(strm);
                if self.external.c.memory.get(strm.avail_out()) == 0 {
                    self.external.c.memory.set(s.last_flush(), -1);
                    return 0;
                }
            }
        }
        if flush != 4 {
            return 0;
        }
        if self.external.c.memory.get(s.wrap()) <= 0 {
            return 1;
        }
        if self.external.c.memory.get(s.wrap()) == 2 {
            {
                let old_26 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_26.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_26), (self.external.c.memory.get(strm.adler()) & 255) as u8);
            }
            {
                let old_27 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_27.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_27), (self.external.c.memory.get(strm.adler()) >> 8 & 255) as u8);
            }
            {
                let old_28 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_28.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_28), (self.external.c.memory.get(strm.adler()) >> 16 & 255) as u8);
            }
            {
                let old_29 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_29.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_29), (self.external.c.memory.get(strm.adler()) >> 24 & 255) as u8);
            }
            {
                let old_30 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_30.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_30), (self.external.c.memory.get(strm.total_in()) & 255) as u8);
            }
            {
                let old_31 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_31.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_31), (self.external.c.memory.get(strm.total_in()) >> 8 & 255) as u8);
            }
            {
                let old_32 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_32.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_32), (self.external.c.memory.get(strm.total_in()) >> 16 & 255) as u8);
            }
            {
                let old_33 = self.external.c.memory.get(s.pending());
                self.external.c.memory.set(s.pending(), old_33.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(old_33), (self.external.c.memory.get(strm.total_in()) >> 24 & 255) as u8);
            }
        } else {
            self.putShortMSB(s, (self.external.c.memory.get(strm.adler()) >> 16) as u32);
            self.putShortMSB(s, (self.external.c.memory.get(strm.adler()) & 65535) as u32);
        }
        self.flush_pending(strm);
        if self.external.c.memory.get(s.wrap()) > 0 {
            self.external.c.memory.set(s.wrap(), -self.external.c.memory.get(s.wrap()));
        }
        if self.external.c.memory.get(s.pending()) != 0 { 0 } else { 1 }
    }

    pub(crate) fn deflateEnd(&mut self, strm: Ptr<ZStreamS>) -> i32 {
        let mut status: i32 = 0;
        if self.deflateStateCheck(strm) != 0 {
            return -2;
        }
        status = self.external.c.memory.get(self.external.c.memory.get(strm.state()).status());
        {
            if !self.external.c.memory.get(self.external.c.memory.get(strm.state()).pending_buf()).is_null() {
                self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(self.external.c.memory.get(strm.state()).pending_buf()).cast::<Void>());
            }
        }
        {
            if !self.external.c.memory.get(self.external.c.memory.get(strm.state()).head()).is_null() {
                self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(self.external.c.memory.get(strm.state()).head()).cast::<Void>());
            }
        }
        {
            if !self.external.c.memory.get(self.external.c.memory.get(strm.state()).prev()).is_null() {
                self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(self.external.c.memory.get(strm.state()).prev()).cast::<Void>());
            }
        }
        {
            if !self.external.c.memory.get(self.external.c.memory.get(strm.state()).window()).is_null() {
                self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(self.external.c.memory.get(strm.state()).window()).cast::<Void>());
            }
        }
        self.call_7(self.external.c.memory.get(strm.zfree()), self.external.c.memory.get(strm.opaque()), self.external.c.memory.get(strm.state()).cast::<Void>());
        self.external.c.memory.set(strm.state(), Ptr::null());
        if status == 113 { -3 } else { 0 }
    }

    fn read_buf(&mut self, strm: Ptr<ZStreamS>, buf: Ptr<u8>, size: u32) -> u32 {
        let mut len: u32 = self.external.c.memory.get(strm.avail_in());
        if len > size {
            len = size;
        }
        if len == 0 {
            return 0;
        }
        self.external.c.memory.set(strm.avail_in(), self.external.c.memory.get(strm.avail_in()).wrapping_sub(len));
        self.external.c.memory.memcpy(buf.cast::<Void>(), self.external.c.memory.get(strm.next_in()).cast::<Void>(), len as u64);
        if self.external.c.memory.get(self.external.c.memory.get(strm.state()).wrap()) == 1 {
            let value = self.adler32(self.external.c.memory.get(strm.adler()), buf, len);
            self.external.c.memory.set(strm.adler(), value);
        } else if self.external.c.memory.get(self.external.c.memory.get(strm.state()).wrap()) == 2 {
            let value_2 = self.crc32(self.external.c.memory.get(strm.adler()), buf, len);
            self.external.c.memory.set(strm.adler(), value_2);
        }
        self.external.c.memory.set(strm.next_in(), self.external.c.memory.get(strm.next_in()).at(len));
        self.external.c.memory.set(strm.total_in(), self.external.c.memory.get(strm.total_in()).wrapping_add(len as u64));
        len
    }

    fn lm_init(&mut self, s: Ptr<InternalState>) {
        self.external.c.memory.set(s.window_size(), 2_u64.wrapping_mul(self.external.c.memory.get(s.w_size()) as u64));
        self.external.c.memory.set(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.hash_size()).wrapping_sub(1)), 0);
        self.external.c.memory.memset(self.external.c.memory.get(s.head()).cast::<u8>().cast::<Void>(), 0, (self.external.c.memory.get(s.hash_size()).wrapping_sub(1) as u64).wrapping_mul(2));
        self.external.c.memory.set(s.max_lazy_match(), self.external.c.memory.get(self.external.c.configuration_table.at(self.external.c.memory.get(s.level())).max_lazy()) as u32);
        self.external.c.memory.set(s.good_match(), self.external.c.memory.get(self.external.c.configuration_table.at(self.external.c.memory.get(s.level())).good_length()) as u32);
        self.external.c.memory.set(s.nice_match(), self.external.c.memory.get(self.external.c.configuration_table.at(self.external.c.memory.get(s.level())).nice_length()) as i32);
        self.external.c.memory.set(s.max_chain_length(), self.external.c.memory.get(self.external.c.configuration_table.at(self.external.c.memory.get(s.level())).max_chain()) as u32);
        self.external.c.memory.set(s.strstart(), 0);
        self.external.c.memory.set(s.block_start(), 0);
        self.external.c.memory.set(s.lookahead(), 0);
        self.external.c.memory.set(s.insert(), 0);
        self.external.c.memory.set(s.prev_length(), 2);
        self.external.c.memory.set(s.match_length(), 2);
        self.external.c.memory.set(s.match_available(), 0);
        self.external.c.memory.set(s.ins_h(), 0);
    }

    fn longest_match(&mut self, s: Ptr<InternalState>, mut cur_match: u32) -> u32 {
        let mut chain_length: u32 = self.external.c.memory.get(s.max_chain_length());
        let mut scan: Ptr<u8> = self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()));
        let mut match_: Ptr<u8> = Ptr::null();
        let mut len: i32 = 0;
        let mut best_len: i32 = self.external.c.memory.get(s.prev_length()) as i32;
        let mut nice_match: i32 = self.external.c.memory.get(s.nice_match());
        let limit: u32 = if self.external.c.memory.get(s.strstart()) > self.external.c.memory.get(s.w_size()).wrapping_sub(262) { self.external.c.memory.get(s.strstart()).wrapping_sub(self.external.c.memory.get(s.w_size()).wrapping_sub(262)) } else { 0 };
        let prev: Ptr<u16> = self.external.c.memory.get(s.prev());
        let wmask: u32 = self.external.c.memory.get(s.w_mask());
        let strend: Ptr<u8> = self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())).at(258);
        let mut scan_end1: u8 = self.external.c.memory.get(scan.at(best_len - 1));
        let mut scan_end: u8 = self.external.c.memory.get(scan.at(best_len));
        if self.external.c.memory.get(s.prev_length()) >= self.external.c.memory.get(s.good_match()) {
            chain_length >>= 2;
        }
        if nice_match as u32 > self.external.c.memory.get(s.lookahead()) {
            nice_match = self.external.c.memory.get(s.lookahead()) as i32;
        }
        'repeat: loop {
            'step: {
                match_ = self.external.c.memory.get(s.window()).at(cur_match);
                if self.external.c.memory.get(match_.at(best_len)) as i32 != scan_end as i32 || self.external.c.memory.get(match_.at(best_len - 1)) as i32 != scan_end1 as i32 || self.external.c.memory.get(match_) as i32 != self.external.c.memory.get(scan) as i32 || {
                    match_ = match_.at(1);
                    self.external.c.memory.get(match_) as i32 != self.external.c.memory.get(scan.at(1)) as i32
                } {
                    break 'step;
                }
                scan = scan.at(2);
                match_ = match_.at(1);
                loop {
                    scan = scan.at(1);
                    match_ = match_.at(1);
                    if !(self.external.c.memory.get(scan) as i32 == self.external.c.memory.get(match_) as i32 && {
                        scan = scan.at(1);
                        match_ = match_.at(1);
                        self.external.c.memory.get(scan) as i32 == self.external.c.memory.get(match_) as i32
                    } && {
                        scan = scan.at(1);
                        match_ = match_.at(1);
                        self.external.c.memory.get(scan) as i32 == self.external.c.memory.get(match_) as i32
                    } && {
                        scan = scan.at(1);
                        match_ = match_.at(1);
                        self.external.c.memory.get(scan) as i32 == self.external.c.memory.get(match_) as i32
                    } && {
                        scan = scan.at(1);
                        match_ = match_.at(1);
                        self.external.c.memory.get(scan) as i32 == self.external.c.memory.get(match_) as i32
                    } && {
                        scan = scan.at(1);
                        match_ = match_.at(1);
                        self.external.c.memory.get(scan) as i32 == self.external.c.memory.get(match_) as i32
                    } && {
                        scan = scan.at(1);
                        match_ = match_.at(1);
                        self.external.c.memory.get(scan) as i32 == self.external.c.memory.get(match_) as i32
                    } && {
                        scan = scan.at(1);
                        match_ = match_.at(1);
                        self.external.c.memory.get(scan) as i32 == self.external.c.memory.get(match_) as i32
                    } && scan < strend) {
                        break;
                    }
                }
                len = 258 - strend.since(scan) as i32;
                scan = strend.at(-258);
                if len > best_len {
                    self.external.c.memory.set(s.match_start(), cur_match);
                    best_len = len;
                    if len >= nice_match {
                        break 'repeat;
                    }
                    scan_end1 = self.external.c.memory.get(scan.at(best_len - 1));
                    scan_end = self.external.c.memory.get(scan.at(best_len));
                }
            }
            cur_match = self.external.c.memory.get(prev.at(cur_match & wmask)) as u32;
            if !(cur_match > limit && {
                chain_length = chain_length.wrapping_sub(1);
                chain_length != 0
            }) {
                break;
            }
        }
        if (best_len as u32) <= self.external.c.memory.get(s.lookahead()) {
            return best_len as u32;
        }
        self.external.c.memory.get(s.lookahead())
    }

    fn fill_window(&mut self, s: Ptr<InternalState>) {
        let mut n: u32 = 0;
        let mut more: u32 = 0;
        let wsize: u32 = self.external.c.memory.get(s.w_size());
        'repeat: loop {
            more = self.external.c.memory.get(s.window_size()).wrapping_sub(self.external.c.memory.get(s.lookahead()) as u64).wrapping_sub(self.external.c.memory.get(s.strstart()) as u64) as u32;
            if self.external.c.memory.get(s.strstart()) >= wsize.wrapping_add(self.external.c.memory.get(s.w_size()).wrapping_sub(262)) {
                self.external.c.memory.memcpy(self.external.c.memory.get(s.window()).cast::<Void>(), self.external.c.memory.get(s.window()).at(wsize).cast::<Void>(), wsize.wrapping_sub(more) as u64);
                self.external.c.memory.set(s.match_start(), self.external.c.memory.get(s.match_start()).wrapping_sub(wsize));
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_sub(wsize));
                self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.block_start()) - wsize as i64);
                if self.external.c.memory.get(s.insert()) > self.external.c.memory.get(s.strstart()) {
                    self.external.c.memory.set(s.insert(), self.external.c.memory.get(s.strstart()));
                }
                self.slide_hash(s);
                more = more.wrapping_add(wsize);
            }
            if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()) == 0 {
                break 'repeat;
            }
            n = self.read_buf(self.external.c.memory.get(s.strm()), self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())).at(self.external.c.memory.get(s.lookahead())), more);
            self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_add(n));
            if self.external.c.memory.get(s.lookahead()).wrapping_add(self.external.c.memory.get(s.insert())) >= 3 {
                let mut str: u32 = self.external.c.memory.get(s.strstart()).wrapping_sub(self.external.c.memory.get(s.insert()));
                self.external.c.memory.set(s.ins_h(), self.external.c.memory.get(self.external.c.memory.get(s.window()).at(str)) as u32);
                self.external.c.memory.set(s.ins_h(), (self.external.c.memory.get(s.ins_h()) << self.external.c.memory.get(s.hash_shift()) ^ self.external.c.memory.get(self.external.c.memory.get(s.window()).at(str.wrapping_add(1))) as u32) & self.external.c.memory.get(s.hash_mask()));
                while self.external.c.memory.get(s.insert()) != 0 {
                    self.external.c.memory.set(s.ins_h(), (self.external.c.memory.get(s.ins_h()) << self.external.c.memory.get(s.hash_shift()) ^ self.external.c.memory.get(self.external.c.memory.get(s.window()).at(str.wrapping_add(3).wrapping_sub(1))) as u32) & self.external.c.memory.get(s.hash_mask()));
                    self.external.c.memory.set(self.external.c.memory.get(s.prev()).at(str & self.external.c.memory.get(s.w_mask())), self.external.c.memory.get(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h()))));
                    self.external.c.memory.set(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())), str as u16);
                    str = str.wrapping_add(1);
                    self.external.c.memory.set(s.insert(), self.external.c.memory.get(s.insert()).wrapping_sub(1));
                    if self.external.c.memory.get(s.lookahead()).wrapping_add(self.external.c.memory.get(s.insert())) < 3 {
                        break;
                    }
                }
            }
            if !(self.external.c.memory.get(s.lookahead()) < 262 && self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()) != 0) {
                break;
            }
        }
        if self.external.c.memory.get(s.high_water()) < self.external.c.memory.get(s.window_size()) {
            let curr: u64 = (self.external.c.memory.get(s.strstart()) as u64).wrapping_add(self.external.c.memory.get(s.lookahead()) as u64);
            let mut init: u64 = 0;
            if self.external.c.memory.get(s.high_water()) < curr {
                init = self.external.c.memory.get(s.window_size()).wrapping_sub(curr);
                if init > 258 {
                    init = 258;
                }
                self.external.c.memory.memset(self.external.c.memory.get(s.window()).at(curr).cast::<Void>(), 0, init as u32 as u64);
                self.external.c.memory.set(s.high_water(), curr.wrapping_add(init));
            } else if self.external.c.memory.get(s.high_water()) < curr.wrapping_add(258) {
                init = curr.wrapping_add(258).wrapping_sub(self.external.c.memory.get(s.high_water()));
                if init > self.external.c.memory.get(s.window_size()).wrapping_sub(self.external.c.memory.get(s.high_water())) {
                    init = self.external.c.memory.get(s.window_size()).wrapping_sub(self.external.c.memory.get(s.high_water()));
                }
                self.external.c.memory.memset(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.high_water())).cast::<Void>(), 0, init as u32 as u64);
                self.external.c.memory.set(s.high_water(), self.external.c.memory.get(s.high_water()).wrapping_add(init));
            }
        }
    }

    pub(crate) fn deflate_stored(&mut self, s: Ptr<InternalState>, flush: i32) -> u32 {
        let mut min_block: u32 = (if self.external.c.memory.get(s.pending_buf_size()).wrapping_sub(5) > self.external.c.memory.get(s.w_size()) as u64 { self.external.c.memory.get(s.w_size()) as u64 } else { self.external.c.memory.get(s.pending_buf_size()).wrapping_sub(5) }) as u32;
        let mut len: u32 = 0;
        let mut left: u32 = 0;
        let mut have: u32 = 0;
        let mut last: u32 = 0;
        let mut used: u32 = self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in());
        'repeat: loop {
            len = 65535;
            have = (self.external.c.memory.get(s.bi_valid()) + 42 >> 3) as u32;
            if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) < have {
                break 'repeat;
            }
            have = self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()).wrapping_sub(have);
            left = (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u32;
            if len as u64 > (left as u64).wrapping_add(self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()) as u64) {
                len = left.wrapping_add(self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()));
            }
            if len > have {
                len = have;
            }
            if len < min_block && (len == 0 && flush != 4 || flush == 0 || len != left.wrapping_add(self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()))) {
                break 'repeat;
            }
            last = (if flush == 4 && len == left.wrapping_add(self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in())) { 1 } else { 0 }) as u32;
            self._tr_stored_block(s, Ptr::null(), 0, last as i32);
            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(self.external.c.memory.get(s.pending()).wrapping_sub(4)), len as u8);
            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(self.external.c.memory.get(s.pending()).wrapping_sub(3)), (len >> 8) as u8);
            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(self.external.c.memory.get(s.pending()).wrapping_sub(2)), !len as u8);
            self.external.c.memory.set(self.external.c.memory.get(s.pending_buf()).at(self.external.c.memory.get(s.pending()).wrapping_sub(1)), (!len >> 8) as u8);
            self.flush_pending(self.external.c.memory.get(s.strm()));
            if left != 0 {
                if left > len {
                    left = len;
                }
                self.external.c.memory.memcpy(self.external.c.memory.get(self.external.c.memory.get(s.strm()).next_out()).cast::<Void>(), self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start())).cast::<Void>(), left as u64);
                let place = self.external.c.memory.get(s.strm()).next_out();
                self.external.c.memory.set(place, self.external.c.memory.get(place).at(left));
                let place_2 = self.external.c.memory.get(s.strm()).avail_out();
                self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_sub(left));
                let place_3 = self.external.c.memory.get(s.strm()).total_out();
                self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_add(left as u64));
                self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.block_start()) + left as i64);
                len = len.wrapping_sub(left);
            }
            if len != 0 {
                self.read_buf(self.external.c.memory.get(s.strm()), self.external.c.memory.get(self.external.c.memory.get(s.strm()).next_out()), len);
                let place_4 = self.external.c.memory.get(s.strm()).next_out();
                self.external.c.memory.set(place_4, self.external.c.memory.get(place_4).at(len));
                let place_5 = self.external.c.memory.get(s.strm()).avail_out();
                self.external.c.memory.set(place_5, self.external.c.memory.get(place_5).wrapping_sub(len));
                let place_6 = self.external.c.memory.get(s.strm()).total_out();
                self.external.c.memory.set(place_6, self.external.c.memory.get(place_6).wrapping_add(len as u64));
            }
            if last != 0 {
                break;
            }
        }
        used = used.wrapping_sub(self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()));
        if used != 0 {
            if used >= self.external.c.memory.get(s.w_size()) {
                self.external.c.memory.set(s.matches(), 2);
                self.external.c.memory.memcpy(self.external.c.memory.get(s.window()).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(s.strm()).next_in()).at(-(self.external.c.memory.get(s.w_size()) as i64)).cast::<Void>(), self.external.c.memory.get(s.w_size()) as u64);
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.w_size()));
                self.external.c.memory.set(s.insert(), self.external.c.memory.get(s.strstart()));
            } else {
                if self.external.c.memory.get(s.window_size()).wrapping_sub(self.external.c.memory.get(s.strstart()) as u64) <= used as u64 {
                    self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_sub(self.external.c.memory.get(s.w_size())));
                    self.external.c.memory.memcpy(self.external.c.memory.get(s.window()).cast::<Void>(), self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.w_size())).cast::<Void>(), self.external.c.memory.get(s.strstart()) as u64);
                    if self.external.c.memory.get(s.matches()) < 2 {
                        self.external.c.memory.set(s.matches(), self.external.c.memory.get(s.matches()).wrapping_add(1));
                    }
                    if self.external.c.memory.get(s.insert()) > self.external.c.memory.get(s.strstart()) {
                        self.external.c.memory.set(s.insert(), self.external.c.memory.get(s.strstart()));
                    }
                }
                self.external.c.memory.memcpy(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())).cast::<Void>(), self.external.c.memory.get(self.external.c.memory.get(s.strm()).next_in()).at(-(used as i64)).cast::<Void>(), used as u64);
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(used));
                self.external.c.memory.set(s.insert(), self.external.c.memory.get(s.insert()).wrapping_add(if used > self.external.c.memory.get(s.w_size()).wrapping_sub(self.external.c.memory.get(s.insert())) { self.external.c.memory.get(s.w_size()).wrapping_sub(self.external.c.memory.get(s.insert())) } else { used }));
            }
            self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
        }
        if self.external.c.memory.get(s.high_water()) < self.external.c.memory.get(s.strstart()) as u64 {
            self.external.c.memory.set(s.high_water(), self.external.c.memory.get(s.strstart()) as u64);
        }
        if last != 0 {
            return 3;
        }
        if flush != 0 && flush != 4 && self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()) == 0 && self.external.c.memory.get(s.strstart()) as i64 == self.external.c.memory.get(s.block_start()) {
            return 1;
        }
        have = self.external.c.memory.get(s.window_size()).wrapping_sub(self.external.c.memory.get(s.strstart()) as u64) as u32;
        if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()) > have && self.external.c.memory.get(s.block_start()) >= self.external.c.memory.get(s.w_size()) as i64 {
            self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.block_start()) - self.external.c.memory.get(s.w_size()) as i64);
            self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_sub(self.external.c.memory.get(s.w_size())));
            self.external.c.memory.memcpy(self.external.c.memory.get(s.window()).cast::<Void>(), self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.w_size())).cast::<Void>(), self.external.c.memory.get(s.strstart()) as u64);
            if self.external.c.memory.get(s.matches()) < 2 {
                self.external.c.memory.set(s.matches(), self.external.c.memory.get(s.matches()).wrapping_add(1));
            }
            have = have.wrapping_add(self.external.c.memory.get(s.w_size()));
            if self.external.c.memory.get(s.insert()) > self.external.c.memory.get(s.strstart()) {
                self.external.c.memory.set(s.insert(), self.external.c.memory.get(s.strstart()));
            }
        }
        if have > self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()) {
            have = self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in());
        }
        if have != 0 {
            self.read_buf(self.external.c.memory.get(s.strm()), self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())), have);
            self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(have));
            self.external.c.memory.set(s.insert(), self.external.c.memory.get(s.insert()).wrapping_add(if have > self.external.c.memory.get(s.w_size()).wrapping_sub(self.external.c.memory.get(s.insert())) { self.external.c.memory.get(s.w_size()).wrapping_sub(self.external.c.memory.get(s.insert())) } else { have }));
        }
        if self.external.c.memory.get(s.high_water()) < self.external.c.memory.get(s.strstart()) as u64 {
            self.external.c.memory.set(s.high_water(), self.external.c.memory.get(s.strstart()) as u64);
        }
        have = (self.external.c.memory.get(s.bi_valid()) + 42 >> 3) as u32;
        have = (if self.external.c.memory.get(s.pending_buf_size()).wrapping_sub(have as u64) > 65535 { 65535 } else { self.external.c.memory.get(s.pending_buf_size()).wrapping_sub(have as u64) }) as u32;
        min_block = if have > self.external.c.memory.get(s.w_size()) { self.external.c.memory.get(s.w_size()) } else { have };
        left = (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u32;
        if left >= min_block || (left != 0 || flush == 4) && flush != 0 && self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()) == 0 && left <= have {
            len = if left > have { have } else { left };
            last = (if flush == 4 && self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_in()) == 0 && len == left { 1 } else { 0 }) as u32;
            self._tr_stored_block(s, self.external.c.memory.get(s.window()).cast::<i8>().at(self.external.c.memory.get(s.block_start())), len as u64, last as i32);
            self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.block_start()) + len as i64);
            self.flush_pending(self.external.c.memory.get(s.strm()));
        }
        (if last != 0 { 2 } else { 0 }) as u32
    }

    pub(crate) fn deflate_fast(&mut self, s: Ptr<InternalState>, flush: i32) -> u32 {
        let mut hash_head: u32 = 0;
        let mut bflush: i32 = 0;
        loop {
            if self.external.c.memory.get(s.lookahead()) < 262 {
                self.fill_window(s);
                if self.external.c.memory.get(s.lookahead()) < 262 && flush == 0 {
                    return 0;
                }
                if self.external.c.memory.get(s.lookahead()) == 0 {
                    break;
                }
            }
            hash_head = 0;
            if self.external.c.memory.get(s.lookahead()) >= 3 {
                self.external.c.memory.set(s.ins_h(), (self.external.c.memory.get(s.ins_h()) << self.external.c.memory.get(s.hash_shift()) ^ self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()).wrapping_add(2))) as u32) & self.external.c.memory.get(s.hash_mask()));
                let value = self.external.c.memory.get(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())));
                self.external.c.memory.set(self.external.c.memory.get(s.prev()).at(self.external.c.memory.get(s.strstart()) & self.external.c.memory.get(s.w_mask())), value);
                hash_head = value as u32;
                self.external.c.memory.set(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())), self.external.c.memory.get(s.strstart()) as u16);
            }
            if hash_head != 0 && self.external.c.memory.get(s.strstart()).wrapping_sub(hash_head) <= self.external.c.memory.get(s.w_size()).wrapping_sub(262) {
                let value_2 = self.longest_match(s, hash_head);
                self.external.c.memory.set(s.match_length(), value_2);
            }
            if self.external.c.memory.get(s.match_length()) >= 3 {
                {
                    let len: u8 = self.external.c.memory.get(s.match_length()).wrapping_sub(3) as u8;
                    let mut dist: u16 = self.external.c.memory.get(s.strstart()).wrapping_sub(self.external.c.memory.get(s.match_start())) as u16;
                    let old = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old), dist as u8);
                    let old_2 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_2.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_2), (dist as i32 >> 8) as u8);
                    let old_3 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_3.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_3), len);
                    dist = dist.wrapping_sub(1);
                    let place = s.dyn_ltree().at(self.external.c.memory.get(self.external.c._length_code.at(len)) as i32 + 256 + 1).fc().freq();
                    self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(1));
                    let place_2 = s.dyn_dtree().at(if (dist as i32) < 256 { self.external.c.memory.get(self.external.c._dist_code.at(dist)) as i32 } else { self.external.c.memory.get(self.external.c._dist_code.at(256 + (dist as i32 >> 7))) as i32 }).fc().freq();
                    self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_add(1));
                    bflush = i32::from(self.external.c.memory.get(s.sym_next()) == self.external.c.memory.get(s.sym_end()));
                }
                self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_sub(self.external.c.memory.get(s.match_length())));
                if self.external.c.memory.get(s.match_length()) <= self.external.c.memory.get(s.max_lazy_match()) && self.external.c.memory.get(s.lookahead()) >= 3 {
                    self.external.c.memory.set(s.match_length(), self.external.c.memory.get(s.match_length()).wrapping_sub(1));
                    loop {
                        self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
                        self.external.c.memory.set(s.ins_h(), (self.external.c.memory.get(s.ins_h()) << self.external.c.memory.get(s.hash_shift()) ^ self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()).wrapping_add(2))) as u32) & self.external.c.memory.get(s.hash_mask()));
                        let value_3 = self.external.c.memory.get(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())));
                        self.external.c.memory.set(self.external.c.memory.get(s.prev()).at(self.external.c.memory.get(s.strstart()) & self.external.c.memory.get(s.w_mask())), value_3);
                        hash_head = value_3 as u32;
                        self.external.c.memory.set(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())), self.external.c.memory.get(s.strstart()) as u16);
                        self.external.c.memory.set(s.match_length(), self.external.c.memory.get(s.match_length()).wrapping_sub(1));
                        if self.external.c.memory.get(s.match_length()) == 0 {
                            break;
                        }
                    }
                    self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
                } else {
                    self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(self.external.c.memory.get(s.match_length())));
                    self.external.c.memory.set(s.match_length(), 0);
                    self.external.c.memory.set(s.ins_h(), self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()))) as u32);
                    self.external.c.memory.set(s.ins_h(), (self.external.c.memory.get(s.ins_h()) << self.external.c.memory.get(s.hash_shift()) ^ self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()).wrapping_add(1))) as u32) & self.external.c.memory.get(s.hash_mask()));
                }
            } else {
                {
                    let cc: u8 = self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())));
                    let old_4 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_4.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_4), 0);
                    let old_5 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_5.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_5), 0);
                    let old_6 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_6.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_6), cc);
                    let place_3 = s.dyn_ltree().at(cc).fc().freq();
                    self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_add(1));
                    bflush = i32::from(self.external.c.memory.get(s.sym_next()) == self.external.c.memory.get(s.sym_end()));
                }
                self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_sub(1));
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
            }
            if bflush != 0 {
                {
                    self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                    self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                    self.flush_pending(self.external.c.memory.get(s.strm()));
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                    return 0;
                }
            }
        }
        self.external.c.memory.set(s.insert(), if self.external.c.memory.get(s.strstart()) < 2 { self.external.c.memory.get(s.strstart()) } else { 2 });
        if flush == 4 {
            {
                {
                    self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 1);
                    self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                    self.flush_pending(self.external.c.memory.get(s.strm()));
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                    return 2;
                }
            }
            return 3;
        }
        if self.external.c.memory.get(s.sym_next()) != 0 {
            {
                self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                self.flush_pending(self.external.c.memory.get(s.strm()));
            }
            if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                return 0;
            }
        }
        1
    }

    pub(crate) fn deflate_slow(&mut self, s: Ptr<InternalState>, flush: i32) -> u32 {
        let mut hash_head: u32 = 0;
        let mut bflush: i32 = 0;
        loop {
            if self.external.c.memory.get(s.lookahead()) < 262 {
                self.fill_window(s);
                if self.external.c.memory.get(s.lookahead()) < 262 && flush == 0 {
                    return 0;
                }
                if self.external.c.memory.get(s.lookahead()) == 0 {
                    break;
                }
            }
            hash_head = 0;
            if self.external.c.memory.get(s.lookahead()) >= 3 {
                self.external.c.memory.set(s.ins_h(), (self.external.c.memory.get(s.ins_h()) << self.external.c.memory.get(s.hash_shift()) ^ self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()).wrapping_add(2))) as u32) & self.external.c.memory.get(s.hash_mask()));
                let value = self.external.c.memory.get(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())));
                self.external.c.memory.set(self.external.c.memory.get(s.prev()).at(self.external.c.memory.get(s.strstart()) & self.external.c.memory.get(s.w_mask())), value);
                hash_head = value as u32;
                self.external.c.memory.set(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())), self.external.c.memory.get(s.strstart()) as u16);
            }
            self.external.c.memory.set(s.prev_length(), self.external.c.memory.get(s.match_length()));
            self.external.c.memory.set(s.prev_match(), self.external.c.memory.get(s.match_start()));
            self.external.c.memory.set(s.match_length(), 2);
            if hash_head != 0 && self.external.c.memory.get(s.prev_length()) < self.external.c.memory.get(s.max_lazy_match()) && self.external.c.memory.get(s.strstart()).wrapping_sub(hash_head) <= self.external.c.memory.get(s.w_size()).wrapping_sub(262) {
                let value_2 = self.longest_match(s, hash_head);
                self.external.c.memory.set(s.match_length(), value_2);
                if self.external.c.memory.get(s.match_length()) <= 5 && (self.external.c.memory.get(s.strategy()) == 1 || self.external.c.memory.get(s.match_length()) == 3 && self.external.c.memory.get(s.strstart()).wrapping_sub(self.external.c.memory.get(s.match_start())) > 4096) {
                    self.external.c.memory.set(s.match_length(), 2);
                }
            }
            if self.external.c.memory.get(s.prev_length()) >= 3 && self.external.c.memory.get(s.match_length()) <= self.external.c.memory.get(s.prev_length()) {
                let max_insert: u32 = self.external.c.memory.get(s.strstart()).wrapping_add(self.external.c.memory.get(s.lookahead())).wrapping_sub(3);
                {
                    let len: u8 = self.external.c.memory.get(s.prev_length()).wrapping_sub(3) as u8;
                    let mut dist: u16 = self.external.c.memory.get(s.strstart()).wrapping_sub(1).wrapping_sub(self.external.c.memory.get(s.prev_match())) as u16;
                    let old = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old), dist as u8);
                    let old_2 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_2.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_2), (dist as i32 >> 8) as u8);
                    let old_3 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_3.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_3), len);
                    dist = dist.wrapping_sub(1);
                    let place = s.dyn_ltree().at(self.external.c.memory.get(self.external.c._length_code.at(len)) as i32 + 256 + 1).fc().freq();
                    self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(1));
                    let place_2 = s.dyn_dtree().at(if (dist as i32) < 256 { self.external.c.memory.get(self.external.c._dist_code.at(dist)) as i32 } else { self.external.c.memory.get(self.external.c._dist_code.at(256 + (dist as i32 >> 7))) as i32 }).fc().freq();
                    self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_add(1));
                    bflush = i32::from(self.external.c.memory.get(s.sym_next()) == self.external.c.memory.get(s.sym_end()));
                }
                self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_sub(self.external.c.memory.get(s.prev_length()).wrapping_sub(1)));
                self.external.c.memory.set(s.prev_length(), self.external.c.memory.get(s.prev_length()).wrapping_sub(2));
                loop {
                    self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
                    if self.external.c.memory.get(s.strstart()) <= max_insert {
                        self.external.c.memory.set(s.ins_h(), (self.external.c.memory.get(s.ins_h()) << self.external.c.memory.get(s.hash_shift()) ^ self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()).wrapping_add(2))) as u32) & self.external.c.memory.get(s.hash_mask()));
                        let value_3 = self.external.c.memory.get(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())));
                        self.external.c.memory.set(self.external.c.memory.get(s.prev()).at(self.external.c.memory.get(s.strstart()) & self.external.c.memory.get(s.w_mask())), value_3);
                        hash_head = value_3 as u32;
                        self.external.c.memory.set(self.external.c.memory.get(s.head()).at(self.external.c.memory.get(s.ins_h())), self.external.c.memory.get(s.strstart()) as u16);
                    }
                    self.external.c.memory.set(s.prev_length(), self.external.c.memory.get(s.prev_length()).wrapping_sub(1));
                    if self.external.c.memory.get(s.prev_length()) == 0 {
                        break;
                    }
                }
                self.external.c.memory.set(s.match_available(), 0);
                self.external.c.memory.set(s.match_length(), 2);
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
                if bflush != 0 {
                    {
                        self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                        self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                        self.flush_pending(self.external.c.memory.get(s.strm()));
                    }
                    if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                        return 0;
                    }
                }
            } else if self.external.c.memory.get(s.match_available()) != 0 {
                {
                    let cc: u8 = self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()).wrapping_sub(1)));
                    let old_4 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_4.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_4), 0);
                    let old_5 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_5.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_5), 0);
                    let old_6 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_6.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_6), cc);
                    let place_3 = s.dyn_ltree().at(cc).fc().freq();
                    self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_add(1));
                    bflush = i32::from(self.external.c.memory.get(s.sym_next()) == self.external.c.memory.get(s.sym_end()));
                }
                if bflush != 0 {
                    {
                        self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                        self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                        self.flush_pending(self.external.c.memory.get(s.strm()));
                    }
                }
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
                self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_sub(1));
                if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                    return 0;
                }
            } else {
                self.external.c.memory.set(s.match_available(), 1);
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
                self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_sub(1));
            }
        }
        if self.external.c.memory.get(s.match_available()) != 0 {
            {
                let cc: u8 = self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart()).wrapping_sub(1)));
                let old_7 = self.external.c.memory.get(s.sym_next());
                self.external.c.memory.set(s.sym_next(), old_7.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_7), 0);
                let old_8 = self.external.c.memory.get(s.sym_next());
                self.external.c.memory.set(s.sym_next(), old_8.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_8), 0);
                let old_9 = self.external.c.memory.get(s.sym_next());
                self.external.c.memory.set(s.sym_next(), old_9.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_9), cc);
                let place_4 = s.dyn_ltree().at(cc).fc().freq();
                self.external.c.memory.set(place_4, self.external.c.memory.get(place_4).wrapping_add(1));
                bflush = i32::from(self.external.c.memory.get(s.sym_next()) == self.external.c.memory.get(s.sym_end()));
            }
            self.external.c.memory.set(s.match_available(), 0);
        }
        self.external.c.memory.set(s.insert(), if self.external.c.memory.get(s.strstart()) < 2 { self.external.c.memory.get(s.strstart()) } else { 2 });
        if flush == 4 {
            {
                {
                    self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 1);
                    self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                    self.flush_pending(self.external.c.memory.get(s.strm()));
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                    return 2;
                }
            }
            return 3;
        }
        if self.external.c.memory.get(s.sym_next()) != 0 {
            {
                self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                self.flush_pending(self.external.c.memory.get(s.strm()));
            }
            if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                return 0;
            }
        }
        1
    }

    fn deflate_rle(&mut self, s: Ptr<InternalState>, flush: i32) -> u32 {
        let mut bflush: i32 = 0;
        let mut prev: u32 = 0;
        let mut scan: Ptr<u8> = Ptr::null();
        let mut strend: Ptr<u8> = Ptr::null();
        loop {
            if self.external.c.memory.get(s.lookahead()) <= 258 {
                self.fill_window(s);
                if self.external.c.memory.get(s.lookahead()) <= 258 && flush == 0 {
                    return 0;
                }
                if self.external.c.memory.get(s.lookahead()) == 0 {
                    break;
                }
            }
            self.external.c.memory.set(s.match_length(), 0);
            if self.external.c.memory.get(s.lookahead()) >= 3 && self.external.c.memory.get(s.strstart()) > 0 {
                scan = self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())).at(-1);
                prev = self.external.c.memory.get(scan) as u32;
                scan = scan.at(1);
                if prev == self.external.c.memory.get(scan) as u32 && {
                    scan = scan.at(1);
                    prev == self.external.c.memory.get(scan) as u32
                } && {
                    scan = scan.at(1);
                    prev == self.external.c.memory.get(scan) as u32
                } {
                    strend = self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())).at(258);
                    loop {
                        scan = scan.at(1);
                        if !(prev == self.external.c.memory.get(scan) as u32 && {
                            scan = scan.at(1);
                            prev == self.external.c.memory.get(scan) as u32
                        } && {
                            scan = scan.at(1);
                            prev == self.external.c.memory.get(scan) as u32
                        } && {
                            scan = scan.at(1);
                            prev == self.external.c.memory.get(scan) as u32
                        } && {
                            scan = scan.at(1);
                            prev == self.external.c.memory.get(scan) as u32
                        } && {
                            scan = scan.at(1);
                            prev == self.external.c.memory.get(scan) as u32
                        } && {
                            scan = scan.at(1);
                            prev == self.external.c.memory.get(scan) as u32
                        } && {
                            scan = scan.at(1);
                            prev == self.external.c.memory.get(scan) as u32
                        } && scan < strend) {
                            break;
                        }
                    }
                    self.external.c.memory.set(s.match_length(), 258_u32.wrapping_sub(strend.since(scan) as u32));
                    if self.external.c.memory.get(s.match_length()) > self.external.c.memory.get(s.lookahead()) {
                        self.external.c.memory.set(s.match_length(), self.external.c.memory.get(s.lookahead()));
                    }
                }
            }
            if self.external.c.memory.get(s.match_length()) >= 3 {
                {
                    let len: u8 = self.external.c.memory.get(s.match_length()).wrapping_sub(3) as u8;
                    let mut dist: u16 = 1;
                    let old = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old), dist as u8);
                    let old_2 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_2.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_2), (dist as i32 >> 8) as u8);
                    let old_3 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_3.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_3), len);
                    dist = dist.wrapping_sub(1);
                    let place = s.dyn_ltree().at(self.external.c.memory.get(self.external.c._length_code.at(len)) as i32 + 256 + 1).fc().freq();
                    self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(1));
                    let place_2 = s.dyn_dtree().at(if (dist as i32) < 256 { self.external.c.memory.get(self.external.c._dist_code.at(dist)) as i32 } else { self.external.c.memory.get(self.external.c._dist_code.at(256 + (dist as i32 >> 7))) as i32 }).fc().freq();
                    self.external.c.memory.set(place_2, self.external.c.memory.get(place_2).wrapping_add(1));
                    bflush = i32::from(self.external.c.memory.get(s.sym_next()) == self.external.c.memory.get(s.sym_end()));
                }
                self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_sub(self.external.c.memory.get(s.match_length())));
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(self.external.c.memory.get(s.match_length())));
                self.external.c.memory.set(s.match_length(), 0);
            } else {
                {
                    let cc: u8 = self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())));
                    let old_4 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_4.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_4), 0);
                    let old_5 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_5.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_5), 0);
                    let old_6 = self.external.c.memory.get(s.sym_next());
                    self.external.c.memory.set(s.sym_next(), old_6.wrapping_add(1));
                    self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_6), cc);
                    let place_3 = s.dyn_ltree().at(cc).fc().freq();
                    self.external.c.memory.set(place_3, self.external.c.memory.get(place_3).wrapping_add(1));
                    bflush = i32::from(self.external.c.memory.get(s.sym_next()) == self.external.c.memory.get(s.sym_end()));
                }
                self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_sub(1));
                self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
            }
            if bflush != 0 {
                {
                    self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                    self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                    self.flush_pending(self.external.c.memory.get(s.strm()));
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                    return 0;
                }
            }
        }
        self.external.c.memory.set(s.insert(), 0);
        if flush == 4 {
            {
                {
                    self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 1);
                    self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                    self.flush_pending(self.external.c.memory.get(s.strm()));
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                    return 2;
                }
            }
            return 3;
        }
        if self.external.c.memory.get(s.sym_next()) != 0 {
            {
                self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                self.flush_pending(self.external.c.memory.get(s.strm()));
            }
            if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                return 0;
            }
        }
        1
    }

    fn deflate_huff(&mut self, s: Ptr<InternalState>, flush: i32) -> u32 {
        let mut bflush: i32 = 0;
        loop {
            if self.external.c.memory.get(s.lookahead()) == 0 {
                self.fill_window(s);
                if self.external.c.memory.get(s.lookahead()) == 0 {
                    if flush == 0 {
                        return 0;
                    }
                    break;
                }
            }
            self.external.c.memory.set(s.match_length(), 0);
            {
                let cc: u8 = self.external.c.memory.get(self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.strstart())));
                let old = self.external.c.memory.get(s.sym_next());
                self.external.c.memory.set(s.sym_next(), old.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old), 0);
                let old_2 = self.external.c.memory.get(s.sym_next());
                self.external.c.memory.set(s.sym_next(), old_2.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_2), 0);
                let old_3 = self.external.c.memory.get(s.sym_next());
                self.external.c.memory.set(s.sym_next(), old_3.wrapping_add(1));
                self.external.c.memory.set(self.external.c.memory.get(s.sym_buf()).at(old_3), cc);
                let place = s.dyn_ltree().at(cc).fc().freq();
                self.external.c.memory.set(place, self.external.c.memory.get(place).wrapping_add(1));
                bflush = i32::from(self.external.c.memory.get(s.sym_next()) == self.external.c.memory.get(s.sym_end()));
            }
            self.external.c.memory.set(s.lookahead(), self.external.c.memory.get(s.lookahead()).wrapping_sub(1));
            self.external.c.memory.set(s.strstart(), self.external.c.memory.get(s.strstart()).wrapping_add(1));
            if bflush != 0 {
                {
                    self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                    self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                    self.flush_pending(self.external.c.memory.get(s.strm()));
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                    return 0;
                }
            }
        }
        self.external.c.memory.set(s.insert(), 0);
        if flush == 4 {
            {
                {
                    self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 1);
                    self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                    self.flush_pending(self.external.c.memory.get(s.strm()));
                }
                if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                    return 2;
                }
            }
            return 3;
        }
        if self.external.c.memory.get(s.sym_next()) != 0 {
            {
                self._tr_flush_block(s, if self.external.c.memory.get(s.block_start()) >= 0 { self.external.c.memory.get(s.window()).at(self.external.c.memory.get(s.block_start()) as u32).cast::<i8>() } else { Ptr::null() }, (self.external.c.memory.get(s.strstart()) as i64 - self.external.c.memory.get(s.block_start())) as u64, 0);
                self.external.c.memory.set(s.block_start(), self.external.c.memory.get(s.strstart()) as i64);
                self.flush_pending(self.external.c.memory.get(s.strm()));
            }
            if self.external.c.memory.get(self.external.c.memory.get(s.strm()).avail_out()) == 0 {
                return 0;
            }
        }
        1
    }
}
